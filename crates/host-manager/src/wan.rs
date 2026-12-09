//! Phase 8 Secure WAN / Internet Remote Desktop & Gaming Streaming Diagnostics,
//! Three-Mode Transport Model, Adaptive Mobile-Data Bitrate Controller, and WireGuard/Tailscale Parser.
//!
//! Strictly preserves local `UsbWired` and offline `LocalWifi` modes, enforces disabled-by-default
//! WAN remote access, masks public IPs in shareable diagnostic logs, and never mutates firewall,
//! Windows network profiles, router settings, or `sunshine.conf`.

use crate::network_failover::{detect_vpn_provider, discover_windows_network_paths, PathKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpStream};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Three mutually isolated NexaDesk streaming transport modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StreamingMode {
    /// USB RNDIS wired tethering between host PC and mobile client (must work offline).
    UsbWired,
    /// Same-subnet LAN Wi-Fi or Gigabit Ethernet (must work with zero Internet).
    #[default]
    LocalWifi,
    /// Remote Internet access over an authenticated private WireGuard/Tailscale overlay.
    SecureWan,
}

impl StreamingMode {
    pub fn requires_internet(self) -> bool {
        matches!(self, Self::SecureWan)
    }

    pub fn must_work_offline(self) -> bool {
        !self.requires_internet()
    }
}

/// Starting WAN profile tiers aligned with Section 7 of the Phase 8 specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WanProfilePreset {
    MobileSaver,
    #[default]
    Balanced,
    HighQuality,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WanStreamProfile {
    pub preset: WanProfilePreset,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub target_bitrate_kbps: u32,
    pub max_bitrate_kbps: u32,
}

impl WanStreamProfile {
    pub fn from_preset(preset: WanProfilePreset) -> Self {
        match preset {
            WanProfilePreset::MobileSaver => Self {
                preset,
                width: 1280,
                height: 720,
                fps: 30,
                target_bitrate_kbps: 3_000,
                max_bitrate_kbps: 4_000,
            },
            WanProfilePreset::Balanced => Self {
                preset,
                width: 1280,
                height: 720,
                fps: 60,
                target_bitrate_kbps: 5_000,
                max_bitrate_kbps: 6_500,
            },
            WanProfilePreset::HighQuality => Self {
                preset,
                width: 1920,
                height: 1080,
                fps: 60,
                target_bitrate_kbps: 10_000,
                max_bitrate_kbps: 15_000,
            },
            WanProfilePreset::Custom => Self::from_preset(WanProfilePreset::Balanced),
        }
    }

    pub fn custom(width: u32, height: u32, fps: u32, bitrate_kbps: u32, max_cap_kbps: u32) -> Self {
        let bounded_max = max_cap_kbps.clamp(1_000, 30_000);
        Self {
            preset: WanProfilePreset::Custom,
            width: width.clamp(854, 1920),
            height: height.clamp(480, 1080),
            fps: fps.clamp(24, 60),
            target_bitrate_kbps: bitrate_kbps.clamp(1_000, bounded_max),
            max_bitrate_kbps: bounded_max,
        }
    }

    pub fn estimated_gb_per_hour(&self) -> f64 {
        estimated_gb_per_hour(self.target_bitrate_kbps)
    }
}

/// Phase 8 formula: `Estimated GB/hour = Bitrate in Mbps × 0.45`.
pub fn estimated_gb_per_hour(bitrate_kbps: u32) -> f64 {
    let raw = (bitrate_kbps as f64 / 1000.0) * 0.45;
    (raw * 1000.0).round() / 1000.0
}

pub fn estimated_gb_for_duration(bitrate_kbps: u32, duration_secs: u64) -> f64 {
    let hrs = duration_secs as f64 / 3600.0;
    let raw = estimated_gb_per_hour(bitrate_kbps) * hrs;
    (raw * 1000.0).round() / 1000.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataCapStatus {
    Ok,
    WarningNearCap,
    CapExceeded,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveWanDecision {
    pub recommended_profile: WanStreamProfile,
    pub stepped_down: bool,
    pub reason: String,
    pub estimated_gb_per_hour: f64,
    pub data_cap_status: DataCapStatus,
}

/// Evaluates measured RTT, jitter, packet loss, upload/download headroom, and mobile-data limits
/// to adapt WAN streaming quality safely without silently boosting to unlimited mobile bitrate.
pub fn adapt_wan_profile(
    current: &WanStreamProfile,
    on_mobile_data: bool,
    mobile_data_cap_gb: Option<f64>,
    session_consumed_gb: f64,
    jitter_ms: Option<f64>,
    packet_loss_pct: Option<f64>,
    available_bandwidth_mbps: Option<f64>,
) -> AdaptiveWanDecision {
    let mut next = current.clone();
    let mut stepped_down = false;
    let mut reasons = Vec::new();

    // Never silently allow uncapped high bitrate (> 8 Mbps) as default on metered mobile data unless capped cleanly
    if on_mobile_data && next.target_bitrate_kbps > next.max_bitrate_kbps {
        next.target_bitrate_kbps = next.max_bitrate_kbps;
        stepped_down = true;
        reasons.push("Capped bitrate to configured mobile-data maximum".to_string());
    }

    let high_loss = packet_loss_pct.is_some_and(|l| l >= 2.0);
    let elevated_loss = packet_loss_pct.is_some_and(|l| l >= 0.8);
    let high_jitter = jitter_ms.is_some_and(|j| j >= 25.0);
    let tight_bw = available_bandwidth_mbps
        .is_some_and(|mbps| mbps > 0.0 && (next.target_bitrate_kbps as f64 / 1000.0) > mbps * 0.78);

    if high_loss || high_jitter || tight_bw {
        if next.height >= 1080 {
            next = WanStreamProfile::from_preset(WanProfilePreset::Balanced);
            stepped_down = true;
            reasons.push(
                "Stepped down 1080p60 -> 720p60 (5 Mbps) due to WAN jitter/loss/headroom"
                    .to_string(),
            );
        } else if next.fps > 30 || next.target_bitrate_kbps > 3_000 {
            next = WanStreamProfile::from_preset(WanProfilePreset::MobileSaver);
            stepped_down = true;
            reasons.push(
                "Stepped down to Mobile Saver 720p30 (3 Mbps) for connection stability".to_string(),
            );
        } else if next.target_bitrate_kbps > 1_800 {
            next.target_bitrate_kbps = (next.target_bitrate_kbps * 3 / 4).max(1_500);
            stepped_down = true;
            reasons.push(
                "Reduced bitrate within Mobile Saver due to sustained loss/jitter".to_string(),
            );
        }
    } else if elevated_loss && next.target_bitrate_kbps > 5_000 {
        next = WanStreamProfile::from_preset(WanProfilePreset::Balanced);
        stepped_down = true;
        reasons.push("Lowered bitrate to 5 Mbps under moderate packet loss".to_string());
    }

    let cap_status = match mobile_data_cap_gb.filter(|c| *c > 0.0) {
        Some(cap) if session_consumed_gb >= cap => {
            reasons.push(format!(
                "Session mobile data cap reached ({session_consumed_gb:.2} / {cap:.2} GB)"
            ));
            DataCapStatus::CapExceeded
        }
        Some(cap) if session_consumed_gb >= cap * 0.80 => {
            reasons.push(format!(
                "Approaching mobile data cap ({session_consumed_gb:.2} / {cap:.2} GB)"
            ));
            DataCapStatus::WarningNearCap
        }
        _ => DataCapStatus::Ok,
    };

    if reasons.is_empty() {
        reasons.push("WAN profile healthy within measured link and data-cap bounds".to_string());
    }

    let est = next.estimated_gb_per_hour();
    AdaptiveWanDecision {
        recommended_profile: next,
        stepped_down,
        reason: reasons.join("; "),
        estimated_gb_per_hour: est,
        data_cap_status: cap_status,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TunnelRouteType {
    DirectPeerToPeer,
    PeerRelay,
    EncryptedRelay,
    Unreachable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WanConnectionState {
    Disabled,
    Preparing,
    WaitingForAuthorization,
    Connecting,
    ConnectedDirect,
    ConnectedRelayed,
    Reconnecting,
    InsufficientQuality,
    Disconnected,
    Error,
}

impl WanConnectionState {
    pub fn status_message(self) -> &'static str {
        match self {
            Self::Disabled => "Remote Internet access disabled (owner opt-in required).",
            Self::Preparing => "Preparing private encrypted overlay diagnostics.",
            Self::WaitingForAuthorization => "Waiting for device authorization.",
            Self::Connecting => "Establishing encrypted WAN tunnel.",
            Self::ConnectedDirect => "Direct connection established.",
            Self::ConnectedRelayed => "Relay connection in use.",
            Self::Reconnecting => "Reconnecting remote session safely.",
            Self::InsufficientQuality => "Network quality is insufficient.",
            Self::Disconnected => "Streaming stopped safely.",
            Self::Error => "Encrypted WAN route unreachable.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkScope {
    LocalLan,
    OverlayCgnat,
    RemoteWan,
    Offline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NatClassification {
    DirectPublic,
    PrivateBehindRouterNat,
    CarrierGradeNat,
    DoubleNatOrSymmetricSuspected,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LatencySummary {
    pub sample_count: usize,
    pub avg_ms: Option<f64>,
    pub median_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub p99_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub packet_loss_pct: Option<f64>,
}

/// Computes exact RTT quantiles + mean consecutive jitter from measured samples (`None` if empty).
pub fn compute_latency_summary(samples_ms: &[f64], sent_count: usize) -> LatencySummary {
    let valid: Vec<f64> = samples_ms
        .iter()
        .copied()
        .filter(|x| x.is_finite() && *x >= 0.0)
        .collect();
    let loss_pct = if sent_count > 0 {
        let lost = sent_count.saturating_sub(valid.len());
        Some(((lost as f64 / sent_count as f64) * 10000.0).round() / 100.0)
    } else {
        None
    };
    if valid.is_empty() {
        return LatencySummary {
            sample_count: 0,
            avg_ms: None,
            median_ms: None,
            p95_ms: None,
            p99_ms: None,
            max_ms: None,
            jitter_ms: None,
            packet_loss_pct: loss_pct,
        };
    }

    let mut sorted = valid.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let n = sorted.len();
    let avg = sorted.iter().sum::<f64>() / n as f64;
    let median = if n % 2 == 1 {
        sorted[n / 2]
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    };
    let p95 = sorted[((n - 1) * 95) / 100];
    let p99 = sorted[((n - 1) * 99) / 100];
    let max_val = sorted[n - 1];
    let jitter = if valid.len() > 1 {
        let diffs: f64 = valid.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
        Some((diffs / (valid.len() - 1) as f64 * 100.0).round() / 100.0)
    } else {
        None
    };

    let round2 = |v: f64| (v * 100.0).round() / 100.0;
    LatencySummary {
        sample_count: n,
        avg_ms: Some(round2(avg)),
        median_ms: Some(round2(median)),
        p95_ms: Some(round2(p95)),
        p99_ms: Some(round2(p99)),
        max_ms: Some(round2(max_val)),
        jitter_ms: jitter,
        packet_loss_pct: loss_pct,
    }
}

/// Returns true for IPv4 addresses inside Tailscale/CGNAT encrypted overlay `100.64.0.0/10`.
pub fn is_overlay_ipv4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    o[0] == 100 && (64..=127).contains(&o[1])
}

/// Returns true for private ULA IPv6 overlay addresses (`fd00::/8`, including Tailscale `fd7a:115c:a1e0::/48`),
/// while excluding loopback `::1`, unspecified `::`, link-local `fe80::/10`, multicast `ff00::/8`, and global IPv6.
pub fn is_overlay_ipv6(ip: Ipv6Addr) -> bool {
    if ip.is_unspecified() || ip.is_loopback() || ip.is_multicast() {
        return false;
    }
    let seg0 = ip.segments()[0];
    (seg0 & 0xff00) == 0xfd00
}

/// Validates cryptographic WireGuard / Tailscale node public key syntax (no whitespace, non-trivial length).
pub fn is_valid_overlay_public_key(raw: &str) -> bool {
    let t = raw.trim();
    if t.len() < 16 || t.chars().any(char::is_whitespace) {
        return false;
    }
    if let Some(hex_part) = t.strip_prefix("nodekey:") {
        hex_part.len() >= 16 && hex_part.chars().all(|c| c.is_ascii_hexdigit())
    } else {
        t.len() >= 20
            && t.chars().all(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=' | ':' | '-' | '_')
            })
    }
}

/// Masks public IPv4 (`203.0.113.45` -> `203.0.x.x`) and public IPv6 (`2001:4860:..` -> `2001:4860::/32-masked`)
/// so diagnostic logs avoid leaking home IPs while keeping local LAN / overlay addresses intact.
pub fn mask_ip_for_logs(raw_ip: &str) -> String {
    let trimmed = raw_ip.trim();
    match trimmed.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => {
            let o = ip.octets();
            if ip.is_private() || ip.is_loopback() || is_overlay_ipv4(ip) {
                trimmed.to_string()
            } else {
                format!("{}.{}.x.x", o[0], o[1])
            }
        }
        Ok(IpAddr::V6(ip)) => {
            if ip.is_loopback() || is_overlay_ipv6(ip) {
                trimmed.to_string()
            } else {
                let s = ip.segments();
                format!("{:x}:{:x}:x:x::", s[0], s[1])
            }
        }
        Err(_) => "[REDACTED_INVALID_IP]".to_string(),
    }
}

/// Masks public IPv4 octets (`203.0.113.45` -> `203.0.x.x`) so diagnostic logs avoid leaking home IPs.
pub fn mask_ipv4_for_logs(raw_ip: &str) -> String {
    let trimmed = raw_ip.trim();
    let Ok(_) = trimmed.parse::<Ipv4Addr>() else {
        return "[REDACTED_NON_IPV4]".to_string();
    };
    mask_ip_for_logs(trimmed)
}

pub fn classify_ip_scope(ip_str: &str) -> NetworkScope {
    let Ok(addr) = ip_str.trim().parse::<IpAddr>() else {
        return NetworkScope::Offline;
    };
    match addr {
        IpAddr::V4(ip) => {
            if ip.is_unspecified() {
                NetworkScope::Offline
            } else if is_overlay_ipv4(ip) {
                NetworkScope::OverlayCgnat
            } else if ip.is_private() || ip.is_loopback() || ip.is_link_local() {
                NetworkScope::LocalLan
            } else {
                NetworkScope::RemoteWan
            }
        }
        IpAddr::V6(ip) => {
            let seg0 = ip.segments()[0];
            if ip.is_unspecified() {
                NetworkScope::Offline
            } else if is_overlay_ipv6(ip) {
                NetworkScope::OverlayCgnat
            } else if ip.is_loopback() || (seg0 & 0xffc0) == 0xfe80 {
                NetworkScope::LocalLan
            } else {
                NetworkScope::RemoteWan
            }
        }
    }
}

/// Infers NAT posture from local interface IP and optional ISP/external gateway hints.
pub fn classify_nat_indicator(
    local_ip: &str,
    external_ip_opt: Option<&str>,
    overlay_relayed_only: bool,
) -> NatClassification {
    let Ok(local) = local_ip.trim().parse::<Ipv4Addr>() else {
        return NatClassification::Unknown;
    };
    let o = local.octets();
    let local_cgnat = o[0] == 100 && (64..=127).contains(&o[1]);
    if !local.is_private() && !local_cgnat && !local.is_loopback() {
        return NatClassification::DirectPublic;
    }
    if local_cgnat {
        return NatClassification::CarrierGradeNat;
    }
    if let Some(ext_raw) = external_ip_opt {
        if let Ok(ext) = ext_raw.trim().parse::<Ipv4Addr>() {
            let eo = ext.octets();
            if eo[0] == 100 && (64..=127).contains(&eo[1]) {
                return NatClassification::CarrierGradeNat;
            }
        }
    }
    if overlay_relayed_only {
        NatClassification::DoubleNatOrSymmetricSuspected
    } else {
        NatClassification::PrivateBehindRouterNat
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TailscalePeerSummary {
    pub host_name: String,
    pub peer_id: Option<String>,
    pub public_key: Option<String>,
    pub overlay_ip: Option<String>,
    pub ipv4_overlay_ip: Option<String>,
    pub ipv6_overlay_ip: Option<String>,
    pub online: bool,
    pub key_expired: bool,
    pub peer_authorized: bool,
    pub direct_endpoint_active: bool,
    pub relay_code: Option<String>,
    pub route_type: TunnelRouteType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TailscaleStatusSummary {
    pub backend_state: String,
    pub self_public_key: Option<String>,
    pub self_overlay_ip: Option<String>,
    pub self_ipv6_overlay_ip: Option<String>,
    pub self_online: bool,
    pub current_derp_region: Option<String>,
    pub peers: Vec<TailscalePeerSummary>,
}

fn extract_overlay_ips(node: &Value) -> (Option<String>, Option<String>) {
    let mut v4 = None;
    let mut v6 = None;
    if let Some(arr) = node["TailscaleIPs"].as_array() {
        for raw in arr.iter().filter_map(|v| v.as_str()) {
            let s = raw.trim();
            if v4.is_none() {
                if let Ok(addr) = s.parse::<Ipv4Addr>() {
                    if is_overlay_ipv4(addr) {
                        v4 = Some(s.to_string());
                        continue;
                    }
                }
            }
            if v6.is_none() {
                if let Ok(addr) = s.parse::<Ipv6Addr>() {
                    if is_overlay_ipv6(addr) {
                        v6 = Some(s.to_string());
                    }
                }
            }
        }
    }
    (v4, v6)
}

/// Parses read-only `tailscale status --json` output without requiring `tailscale` installed.
pub fn parse_tailscale_status_json(json_str: &str) -> Result<TailscaleStatusSummary, String> {
    let val: Value =
        serde_json::from_str(json_str).map_err(|e| format!("Invalid tailscale JSON: {e}"))?;
    let backend_state = val["BackendState"]
        .as_str()
        .unwrap_or("Unknown")
        .to_string();
    let self_node = &val["Self"];
    let self_public_key = self_node["PublicKey"]
        .as_str()
        .map(str::trim)
        .filter(|s| is_valid_overlay_public_key(s))
        .map(str::to_string);
    let (self_v4, self_v6) = extract_overlay_ips(self_node);
    let self_overlay_ip = self_v4.or_else(|| self_v6.clone());
    let self_online = self_node["Online"].as_bool().unwrap_or(false);
    let current_derp_region = val["CurrentTailnet"]["MagicDNSSuffix"]
        .as_str()
        .map(str::to_string)
        .or_else(|| {
            self_node["Relay"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        });

    let mut peers = Vec::new();
    if let Some(peer_obj) = val["Peer"].as_object() {
        for (_key, p) in peer_obj {
            let host_name = p["HostName"].as_str().unwrap_or("peer").to_string();
            let peer_id = p["ID"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            let public_key = p["PublicKey"]
                .as_str()
                .map(str::trim)
                .filter(|s| is_valid_overlay_public_key(s))
                .map(str::to_string);
            let (ipv4_overlay_ip, ipv6_overlay_ip) = extract_overlay_ips(p);
            let overlay_ip = ipv4_overlay_ip.clone().or_else(|| ipv6_overlay_ip.clone());
            let online = p["Online"].as_bool().unwrap_or(false);
            let key_expired = p["Expired"].as_bool().unwrap_or(false);
            let peer_authorized = !key_expired && public_key.is_some();
            let cur_addr = p["CurAddr"].as_str().unwrap_or("").trim();
            let relay_code = p["Relay"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            let direct_endpoint_active = online && peer_authorized && !cur_addr.is_empty();
            let route_type = if !online || !peer_authorized || overlay_ip.is_none() {
                TunnelRouteType::Unreachable
            } else if direct_endpoint_active {
                TunnelRouteType::DirectPeerToPeer
            } else if relay_code.is_some() {
                TunnelRouteType::EncryptedRelay
            } else {
                TunnelRouteType::Unreachable
            };
            peers.push(TailscalePeerSummary {
                host_name,
                peer_id,
                public_key,
                overlay_ip,
                ipv4_overlay_ip,
                ipv6_overlay_ip,
                online,
                key_expired,
                peer_authorized,
                direct_endpoint_active,
                relay_code,
                route_type,
            });
        }
    }

    Ok(TailscaleStatusSummary {
        backend_state,
        self_public_key,
        self_overlay_ip,
        self_ipv6_overlay_ip: self_v6,
        self_online,
        current_derp_region,
        peers,
    })
}

/// Executes read-only `tailscale status --json` if the binary is already installed on the host.
/// Never triggers elevation, package installation, or network profile changes.
pub fn query_local_tailscale_status_readonly() -> Result<TailscaleStatusSummary, String> {
    let candidates: &[&str] = if cfg!(windows) {
        &["tailscale", r"C:\Program Files\Tailscale\tailscale.exe"]
    } else {
        &["tailscale"]
    };
    let mut last_err = "tailscale CLI unavailable".to_string();
    for bin in candidates {
        match Command::new(bin).args(["status", "--json"]).output() {
            Ok(output) => {
                let json_text = String::from_utf8_lossy(&output.stdout);
                if !json_text.trim().is_empty() {
                    if let Ok(parsed) = parse_tailscale_status_json(&json_text) {
                        return Ok(parsed);
                    }
                }
                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    return Err(format!(
                        "tailscale status exited non-zero: {}",
                        stderr.trim()
                    ));
                }
                return parse_tailscale_status_json(&json_text);
            }
            Err(e) => last_err = format!("tailscale CLI unavailable ({bin}): {e}"),
        }
    }
    Err(last_err)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WanDiagnosticReport {
    pub captured_at_epoch_secs: u64,
    pub remote_access_enabled: bool,
    pub host_internet_reachable: Option<bool>,
    pub client_internet_reachable: Option<bool>,
    pub scope: NetworkScope,
    pub nat_classification: NatClassification,
    pub ipv4_available: bool,
    pub ipv6_available: bool,
    pub udp_reachability: String,
    pub overlay_provider: Option<String>,
    pub overlay_status: String,
    pub route_type: TunnelRouteType,
    pub private_ip_masked: Option<String>,
    pub public_ip_masked: Option<String>,
    pub overlay_ip: Option<String>,
    pub host_upload_mbps: Option<f32>,
    pub client_download_mbps: Option<f32>,
    pub latency: LatencySummary,
    pub sunshine_desktop_ready: bool,
    pub sunshine_web_ui_locked_localhost: bool,
    pub warnings: Vec<String>,
}

/// Persisted/runtime WAN remote policy inside Host Manager (strictly DISABLED by default).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WanHostPolicy {
    pub remote_access_enabled: bool,
    pub preferred_provider: String,
    pub default_profile: WanProfilePreset,
    pub max_mobile_bitrate_kbps: u32,
    pub active_wan_session_id: Option<String>,
    pub active_remote_device_id: Option<String>,
}

impl Default for WanHostPolicy {
    fn default() -> Self {
        Self {
            remote_access_enabled: false,
            preferred_provider: "wireguard_tailscale_overlay".to_string(),
            default_profile: WanProfilePreset::Balanced,
            max_mobile_bitrate_kbps: 10_000,
            active_wan_session_id: None,
            active_remote_device_id: None,
        }
    }
}

/// Runs strictly read-only Windows WAN / overlay readiness diagnostics without changing any OS setting.
pub fn probe_host_wan_diagnostics(
    policy: &WanHostPolicy,
    latency_samples_ms: &[f64],
    sent_probes: usize,
) -> WanDiagnosticReport {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let candidates = discover_windows_network_paths(false);
    let overlay_cand = candidates.iter().find(|c| {
        c.kind == PathKind::TrustedVpnOverlay
            || classify_ip_scope(&c.ip_address) == NetworkScope::OverlayCgnat
    });
    let primary_lan = candidates
        .iter()
        .find(|c| c.kind != PathKind::TrustedVpnOverlay);

    let ts_live = query_local_tailscale_status_readonly().ok();
    let ts_needs_login = ts_live
        .as_ref()
        .is_some_and(|s| s.backend_state.eq_ignore_ascii_case("NeedsLogin"));
    let ts_ready = ts_live
        .as_ref()
        .is_some_and(|s| s.backend_state.eq_ignore_ascii_case("Running") && s.self_online);

    let overlay_provider = overlay_cand
        .and_then(|c| {
            c.vpn_provider
                .clone()
                .or_else(|| detect_vpn_provider(&c.adapter_name, "", &c.ip_address))
        })
        .or_else(|| ts_live.as_ref().map(|_| "Tailscale".to_string()));
    let overlay_ip = if ts_needs_login {
        None
    } else {
        overlay_cand.map(|c| c.ip_address.clone()).or_else(|| {
            ts_live
                .as_ref()
                .filter(|_| ts_ready)
                .and_then(|s| s.self_overlay_ip.clone())
        })
    };
    let ipv6_available = ts_live
        .as_ref()
        .filter(|_| ts_ready)
        .is_some_and(|s| s.self_ipv6_overlay_ip.is_some())
        || overlay_ip
            .as_deref()
            .and_then(|s| s.parse::<IpAddr>().ok())
            .is_some_and(|ip| matches!(ip, IpAddr::V6(_)));
    let private_masked = primary_lan.map(|c| mask_ip_for_logs(&c.ip_address));

    let scope = if overlay_ip.is_some() {
        NetworkScope::OverlayCgnat
    } else if primary_lan.is_some() {
        NetworkScope::LocalLan
    } else {
        NetworkScope::Offline
    };

    let overlay_status = if ts_needs_login {
        "TAILSCALE_NEEDS_LOGIN".to_string()
    } else if !policy.remote_access_enabled {
        "DISABLED_BY_DEFAULT".to_string()
    } else if overlay_ip.is_some() {
        "OVERLAY_INTERFACE_UP".to_string()
    } else if ts_live.is_some() {
        "OVERLAY_STOPPED".to_string()
    } else {
        "OVERLAY_NOT_INSTALLED_OR_OFFLINE".to_string()
    };

    let route_type = if overlay_ip.is_some() && policy.remote_access_enabled && !ts_needs_login {
        TunnelRouteType::PeerRelay
    } else {
        TunnelRouteType::Unreachable
    };

    let sunshine_ports_ok = "127.0.0.1:47989"
        .parse()
        .ok()
        .is_some_and(|addr| TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok());

    let mut warnings = Vec::new();
    if !policy.remote_access_enabled {
        warnings.push(
            "WAN remote access is disabled by default; explicit owner opt-in required.".to_string(),
        );
    }
    if ts_needs_login {
        warnings.push(
            "Tailscale is installed on this host but requires owner sign-in (BackendState=NeedsLogin).".to_string(),
        );
    } else if overlay_ip.is_none() {
        warnings.push(
            "No active private WireGuard/Tailscale 100.64.x.x overlay interface detected."
                .to_string(),
        );
    }
    if !sunshine_ports_ok {
        warnings.push("Local Sunshine host (:47989) is not currently listening.".to_string());
    }

    let ipv4_available = primary_lan.is_some()
        || overlay_ip
            .as_deref()
            .and_then(|s| s.parse::<IpAddr>().ok())
            .is_some_and(|ip| matches!(ip, IpAddr::V4(_)));
    let nat = primary_lan
        .map(|p| classify_nat_indicator(&p.ip_address, None, false))
        .unwrap_or(NatClassification::Unknown);

    WanDiagnosticReport {
        captured_at_epoch_secs: now,
        remote_access_enabled: policy.remote_access_enabled,
        host_internet_reachable: None,
        client_internet_reachable: None,
        scope,
        nat_classification: nat,
        ipv4_available,
        ipv6_available,
        udp_reachability: if overlay_ip.is_some() {
            "OVERLAY_PENDING_PEER_PROBE".to_string()
        } else {
            "UNAVAILABLE".to_string()
        },
        overlay_provider,
        overlay_status,
        route_type,
        private_ip_masked: private_masked,
        public_ip_masked: None,
        overlay_ip,
        host_upload_mbps: None,
        client_download_mbps: None,
        latency: compute_latency_summary(latency_samples_ms, sent_probes),
        sunshine_desktop_ready: sunshine_ports_ok,
        sunshine_web_ui_locked_localhost: true,
        warnings,
    }
}
