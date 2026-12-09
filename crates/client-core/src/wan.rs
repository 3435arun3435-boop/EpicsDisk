//! Phase 8 Secure WAN Transport Abstraction, Device Authorization Gate, and Tailscale CLI Provider.
//!
//! Uses `nexadesk-host-manager::wan` models alongside `client-core`'s `TrustedDeviceRegistry`
//! without inventing custom cryptography or breaking local USB Wired / offline Wi-Fi streaming.

use crate::connectivity::{ConnectivityError, TrustedDeviceRegistry};
use nexadesk_host_manager::wan::{
    adapt_wan_profile, is_overlay_ipv4, is_overlay_ipv6, is_valid_overlay_public_key,
    parse_tailscale_status_json, query_local_tailscale_status_readonly, AdaptiveWanDecision,
    StreamingMode, TailscaleStatusSummary, TunnelRouteType, WanConnectionState, WanHostPolicy,
    WanStreamProfile,
};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WanError {
    RemoteAccessDisabledByDefault,
    ModeMismatchRequiresSecureWan,
    UnauthorizedOrRevokedDevice,
    UnauthenticatedPeer(String),
    PeerIdentityMismatch { expected: String, actual: String },
    PeerKeyExpiredOrUnauthorized,
    PublicRawIpRequiresEncryptedOverlay(String),
    OverlayUnavailable(String),
    RouteUnreachable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerIdentityAssertion {
    pub expected_public_key: String,
    pub expected_peer_id: Option<String>,
    pub require_running_backend: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TunnelConnectOutcome {
    pub provider_id: String,
    pub overlay_ip: String,
    pub peer_id: Option<String>,
    pub peer_public_key: String,
    pub peer_authorized: bool,
    pub route_type: TunnelRouteType,
    pub connection_state: WanConnectionState,
    pub status_message: String,
}

/// Extensible secure overlay transport trait supporting WireGuard/Tailscale MVP and future providers.
pub trait WanTunnelProvider: Send + Sync {
    fn provider_id(&self) -> &str;
    fn is_available(&self) -> bool;
    /// Connects to a peer ONLY after verifying both overlay IP (IPv4 CGNAT / IPv6 ULA)
    /// AND the remote peer's cryptographic node identity (`expected_peer_key_or_id`).
    fn connect_to_peer(
        &self,
        expected_peer_key_or_id: &str,
        peer_overlay_ip: &str,
    ) -> Result<TunnelConnectOutcome, WanError>;
    fn disconnect(&mut self) -> WanConnectionState;
}

/// Read-only Tailscale CLI/JSON overlay provider (never auto-installs or runs privileged elevation).
#[derive(Debug, Clone, Default)]
pub struct TailscaleOverlayProvider {
    pub last_status: Option<TailscaleStatusSummary>,
}

impl TailscaleOverlayProvider {
    pub fn from_status_json(json_str: &str) -> Result<Self, WanError> {
        let parsed = parse_tailscale_status_json(json_str).map_err(WanError::OverlayUnavailable)?;
        Ok(Self {
            last_status: Some(parsed),
        })
    }

    pub fn from_local_cli() -> Result<Self, WanError> {
        let parsed =
            query_local_tailscale_status_readonly().map_err(WanError::OverlayUnavailable)?;
        Ok(Self {
            last_status: Some(parsed),
        })
    }

    pub fn connect_to_authenticated_peer(
        &self,
        peer_overlay_addr: &str,
        auth: &PeerIdentityAssertion,
    ) -> Result<TunnelConnectOutcome, WanError> {
        let parsed_addr = validate_wan_overlay_ip(peer_overlay_addr)?;
        let expected_key = auth.expected_public_key.trim();
        if !is_valid_overlay_public_key(expected_key) {
            return Err(WanError::UnauthenticatedPeer(
                "Missing or malformed expected peer cryptographic public key".to_string(),
            ));
        }

        let status = self.last_status.as_ref().ok_or_else(|| {
            WanError::OverlayUnavailable("Tailscale status unavailable".to_string())
        })?;
        if auth.require_running_backend
            && (!status.backend_state.eq_ignore_ascii_case("Running") || !status.self_online)
        {
            return Err(WanError::OverlayUnavailable(format!(
                "Tailscale backend '{}' online={} not ready",
                status.backend_state, status.self_online
            )));
        }

        let normalized_addr = parsed_addr.to_string();
        let peer = status
            .peers
            .iter()
            .find(|p| {
                p.ipv4_overlay_ip.as_deref() == Some(normalized_addr.as_str())
                    || p.ipv6_overlay_ip.as_deref() == Some(normalized_addr.as_str())
            })
            .ok_or_else(|| {
                WanError::OverlayUnavailable(format!(
                    "Overlay peer address '{normalized_addr}' is not present in verified tailnet roster"
                ))
            })?;

        let actual_key = peer.public_key.as_deref().ok_or_else(|| {
            WanError::UnauthenticatedPeer(format!(
                "Peer at '{normalized_addr}' has no cryptographic PublicKey in provider status"
            ))
        })?;

        if peer.key_expired || !peer.peer_authorized {
            return Err(WanError::PeerKeyExpiredOrUnauthorized);
        }

        if actual_key != expected_key {
            return Err(WanError::PeerIdentityMismatch {
                expected: expected_key.to_string(),
                actual: actual_key.to_string(),
            });
        }

        if let Some(exp_id) = auth.expected_peer_id.as_deref() {
            if peer.peer_id.as_deref() != Some(exp_id.trim()) {
                return Err(WanError::PeerIdentityMismatch {
                    expected: exp_id.to_string(),
                    actual: peer.peer_id.clone().unwrap_or_default(),
                });
            }
        }

        let (conn_state, route) = match peer.route_type {
            TunnelRouteType::DirectPeerToPeer => (
                WanConnectionState::ConnectedDirect,
                TunnelRouteType::DirectPeerToPeer,
            ),
            TunnelRouteType::PeerRelay => (
                WanConnectionState::ConnectedRelayed,
                TunnelRouteType::PeerRelay,
            ),
            TunnelRouteType::EncryptedRelay => (
                WanConnectionState::ConnectedRelayed,
                TunnelRouteType::EncryptedRelay,
            ),
            TunnelRouteType::Unreachable => return Err(WanError::RouteUnreachable),
        };

        Ok(TunnelConnectOutcome {
            provider_id: self.provider_id().to_string(),
            overlay_ip: normalized_addr,
            peer_id: peer.peer_id.clone(),
            peer_public_key: actual_key.to_string(),
            peer_authorized: peer.peer_authorized,
            route_type: route,
            connection_state: conn_state,
            status_message: conn_state.status_message().to_string(),
        })
    }
}

impl WanTunnelProvider for TailscaleOverlayProvider {
    fn provider_id(&self) -> &str {
        "tailscale_wireguard"
    }

    fn is_available(&self) -> bool {
        self.last_status
            .as_ref()
            .is_some_and(|s| s.backend_state.eq_ignore_ascii_case("Running") && s.self_online)
    }

    fn connect_to_peer(
        &self,
        expected_peer_key: &str,
        peer_overlay_ip: &str,
    ) -> Result<TunnelConnectOutcome, WanError> {
        let auth = PeerIdentityAssertion {
            expected_public_key: expected_peer_key.to_string(),
            expected_peer_id: None,
            require_running_backend: true,
        };
        self.connect_to_authenticated_peer(peer_overlay_ip, &auth)
    }

    fn disconnect(&mut self) -> WanConnectionState {
        WanConnectionState::Disconnected
    }
}

/// Ensures WAN endpoints use an encrypted overlay address (IPv4 CGNAT `100.64.0.0/10`
/// OR IPv6 ULA `fd00::/8` such as Tailscale `fd7a:115c:a1e0::/48`), rejecting raw public/LAN IPs.
/// NOTE: IP validation alone does NOT authenticate a peer — combine with `PeerIdentityAssertion`!
pub fn validate_wan_overlay_ip(ip_str: &str) -> Result<IpAddr, WanError> {
    let addr: IpAddr = ip_str
        .trim()
        .parse()
        .map_err(|_| WanError::PublicRawIpRequiresEncryptedOverlay(ip_str.to_string()))?;
    let valid = match addr {
        IpAddr::V4(v4) => is_overlay_ipv4(v4),
        IpAddr::V6(v6) => is_overlay_ipv6(v6),
    };
    if valid {
        Ok(addr)
    } else {
        Err(WanError::PublicRawIpRequiresEncryptedOverlay(
            ip_str.trim().to_string(),
        ))
    }
}

/// Security gate evaluated before any WAN remote desktop session is allowed.
pub fn authorize_wan_session(
    mode: StreamingMode,
    policy: &WanHostPolicy,
    registry: &TrustedDeviceRegistry,
    device_id: &str,
    overlay_outcome: &TunnelConnectOutcome,
    now_secs: u64,
) -> Result<WanConnectionState, WanError> {
    if mode != StreamingMode::SecureWan {
        return Err(WanError::ModeMismatchRequiresSecureWan);
    }
    if !policy.remote_access_enabled {
        return Err(WanError::RemoteAccessDisabledByDefault);
    }
    validate_wan_overlay_ip(&overlay_outcome.overlay_ip)?;
    if !overlay_outcome.peer_authorized
        || !is_valid_overlay_public_key(&overlay_outcome.peer_public_key)
    {
        return Err(WanError::UnauthenticatedPeer(
            "Peer lacked valid cryptographic authorization on encrypted overlay".to_string(),
        ));
    }
    if matches!(overlay_outcome.route_type, TunnelRouteType::Unreachable) {
        return Err(WanError::RouteUnreachable);
    }
    match registry.active_device(device_id, now_secs) {
        Ok(dev) if dev.permissions.view => Ok(overlay_outcome.connection_state),
        Ok(_) | Err(ConnectivityError::DeviceRevokedOrExpired) | Err(_) => {
            Err(WanError::UnauthorizedOrRevokedDevice)
        }
    }
}

/// Selects safe adaptive WAN profile while keeping local USB/Wi-Fi paths independent.
pub fn evaluate_wan_stream_health(
    profile: &WanStreamProfile,
    on_mobile_data: bool,
    mobile_data_cap_gb: Option<f64>,
    session_consumed_gb: f64,
    jitter_ms: Option<f64>,
    packet_loss_pct: Option<f64>,
    available_bw_mbps: Option<f64>,
) -> AdaptiveWanDecision {
    adapt_wan_profile(
        profile,
        on_mobile_data,
        mobile_data_cap_gb,
        session_consumed_gb,
        jitter_ms,
        packet_loss_pct,
        available_bw_mbps,
    )
}
