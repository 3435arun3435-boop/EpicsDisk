//! Phase 8 Secure WAN Transport Abstraction, Device Authorization Gate, and Tailscale CLI Provider.
//!
//! Uses `nexadesk-host-manager::wan` models alongside `client-core`'s `TrustedDeviceRegistry`
//! without inventing custom cryptography or breaking local USB Wired / offline Wi-Fi streaming.

use crate::connectivity::{ConnectivityError, TrustedDeviceRegistry};
use nexadesk_host_manager::wan::{
    adapt_wan_profile, parse_tailscale_status_json, AdaptiveWanDecision, StreamingMode,
    TailscaleStatusSummary, TunnelRouteType, WanConnectionState, WanHostPolicy, WanStreamProfile,
};
use serde::{Deserialize, Serialize};
use std::net::Ipv4Addr;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WanError {
    RemoteAccessDisabledByDefault,
    ModeMismatchRequiresSecureWan,
    UnauthorizedOrRevokedDevice,
    PublicRawIpRequiresEncryptedOverlay(String),
    OverlayUnavailable(String),
    RouteUnreachable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TunnelConnectOutcome {
    pub provider_id: String,
    pub overlay_ip: String,
    pub route_type: TunnelRouteType,
    pub connection_state: WanConnectionState,
    pub status_message: String,
}

/// Extensible secure overlay transport trait supporting WireGuard/Tailscale MVP and future providers.
pub trait WanTunnelProvider: Send + Sync {
    fn provider_id(&self) -> &str;
    fn is_available(&self) -> bool;
    fn connect_to_peer(
        &self,
        host_id: &str,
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

    pub fn probe_peer_route(
        &self,
        peer_name_or_ip: &str,
    ) -> Result<TunnelConnectOutcome, WanError> {
        let status = self.last_status.as_ref().ok_or_else(|| {
            WanError::OverlayUnavailable("Tailscale status unavailable".to_string())
        })?;
        let peer = status
            .peers
            .iter()
            .find(|p| {
                p.host_name.eq_ignore_ascii_case(peer_name_or_ip)
                    || p.overlay_ip.as_deref() == Some(peer_name_or_ip)
            })
            .ok_or_else(|| {
                WanError::OverlayUnavailable(format!(
                    "Peer '{peer_name_or_ip}' not found on tailnet"
                ))
            })?;

        let ip = peer.overlay_ip.clone().ok_or_else(|| {
            WanError::OverlayUnavailable("Peer has no IPv4 overlay address".to_string())
        })?;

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
            overlay_ip: ip,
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
        self.last_status.as_ref().is_some_and(|s| s.self_online)
    }

    fn connect_to_peer(
        &self,
        _host_id: &str,
        peer_overlay_ip: &str,
    ) -> Result<TunnelConnectOutcome, WanError> {
        validate_wan_overlay_ip(peer_overlay_ip)?;
        self.probe_peer_route(peer_overlay_ip)
    }

    fn disconnect(&mut self) -> WanConnectionState {
        WanConnectionState::Disconnected
    }
}

/// Ensures WAN targets are strictly inside encrypted overlay CGNAT (`100.64.0.0/10`), never raw public IPv4.
pub fn validate_wan_overlay_ip(ip_str: &str) -> Result<Ipv4Addr, WanError> {
    let ip: Ipv4Addr = ip_str
        .trim()
        .parse()
        .map_err(|_| WanError::PublicRawIpRequiresEncryptedOverlay(ip_str.to_string()))?;
    let oct = ip.octets();
    let is_cgnat_overlay = oct[0] == 100 && (64..=127).contains(&oct[1]);
    if is_cgnat_overlay {
        Ok(ip)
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
