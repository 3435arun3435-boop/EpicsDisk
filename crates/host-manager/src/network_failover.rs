//! Intelligent LAN / Ethernet / Trusted VPN Path Selection, Scoring, Hysteresis & Recovery.
//! Explicitly accounts for external Moonlight Android client reconnection boundaries.

use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PathKind {
    DirectLanWifi,
    WiredEthernet,
    TrustedVpnOverlay,
    ApprovedRemote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConnectionState {
    Discovering,
    LanAvailable,
    LanConnected,
    LanDegraded,
    VpnAvailable,
    VpnConnected,
    VpnDegraded,
    FailingOver,
    Reconnecting,
    Recovered,
    ConnectionFailed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkPathCandidate {
    pub id: String,
    pub adapter_name: String,
    pub kind: PathKind,
    pub ip_address: String,
    pub network_profile: String,
    pub vpn_provider: Option<String>,
    pub nominal_link_mbps: Option<f32>,
    pub is_wifi_24ghz: bool,
    pub sunshine_reachable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PathQualityMetrics {
    pub path_id: String,
    pub rtt_ms: Option<f32>,
    pub p95_rtt_ms: Option<f32>,
    pub jitter_ms: Option<f32>,
    pub packet_loss_pct: Option<f32>,
    pub available_bandwidth_mbps: Option<f32>,
    pub consecutive_failures: u32,
    pub stable_windows: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoredPath {
    pub candidate: NetworkPathCandidate,
    pub score: f32,
    pub healthy: bool,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FailoverDecision {
    pub state: ConnectionState,
    pub active_path_id: Option<String>,
    pub recommended_path_id: Option<String>,
    pub recommended_endpoint: Option<String>,
    pub moonlight_reconnect_required: bool,
    pub transparent_roaming_supported: bool,
    pub notifications: Vec<String>,
    pub scored_paths: Vec<ScoredPath>,
}

#[derive(Debug, Clone)]
pub struct FailoverPolicy {
    pub poor_windows_threshold: u32,
    pub min_switch_score_delta: f32,
    pub cooldown_secs: u64,
}

impl Default for FailoverPolicy {
    fn default() -> Self {
        Self {
            poor_windows_threshold: 3,
            min_switch_score_delta: 15.0,
            cooldown_secs: 45,
        }
    }
}

/// Scores a network candidate by MEASURED streaming quality first (RTT/jitter/loss), never blind link speed.
pub fn score_network_path(
    candidate: &NetworkPathCandidate,
    metrics: Option<&PathQualityMetrics>,
) -> ScoredPath {
    if !candidate.sunshine_reachable {
        return ScoredPath {
            candidate: candidate.clone(),
            score: 0.0,
            healthy: false,
            reason: format!(
                "Sunshine TCP endpoint not reachable on {} ({})",
                candidate.adapter_name, candidate.ip_address
            ),
        };
    }

    let mut base: f32 = match candidate.kind {
        PathKind::DirectLanWifi => 92.0,
        PathKind::WiredEthernet => 95.0,
        PathKind::TrustedVpnOverlay => 76.0,
        PathKind::ApprovedRemote => 65.0,
    };

    if candidate.network_profile.eq_ignore_ascii_case("Public")
        && candidate.kind != PathKind::TrustedVpnOverlay
    {
        base -= 18.0;
    }
    if candidate.is_wifi_24ghz {
        base -= 6.0;
    }

    let Some(m) = metrics else {
        return ScoredPath {
            candidate: candidate.clone(),
            score: base.max(1.0),
            healthy: true,
            reason: "Endpoint reachable; awaiting live RTT/jitter telemetry.".to_string(),
        };
    };

    let mut healthy = m.consecutive_failures == 0;
    let loss = m.packet_loss_pct.unwrap_or(0.0);
    let jitter = m.jitter_ms.unwrap_or(0.0);
    let p95 = m.p95_rtt_ms.or(m.rtt_ms).unwrap_or(5.0);

    if loss >= 2.0 || jitter >= 25.0 || p95 >= 110.0 {
        healthy = false;
    }

    base -= (loss * 14.0).min(45.0);
    base -= (jitter * 0.9).min(30.0);
    if p95 > 20.0 {
        base -= ((p95 - 20.0) * 0.35).min(25.0);
    }

    let final_score = base.clamp(0.0, 100.0);
    let reason = format!(
        "RTT p95={:.1}ms jitter={:.1}ms loss={:.2}% profile={}",
        p95, jitter, loss, candidate.network_profile
    );
    ScoredPath {
        candidate: candidate.clone(),
        score: final_score,
        healthy,
        reason,
    }
}

/// Stateful hysteresis/cooldown controller preventing route flapping on transient ping spikes.
#[derive(Debug, Clone)]
pub struct NetworkFailoverController {
    pub policy: FailoverPolicy,
    pub state: ConnectionState,
    pub active_path_id: Option<String>,
    pub consecutive_poor_windows: u32,
    pub last_switch_epoch_secs: Option<u64>,
    pub awaiting_recovery_verification: bool,
    pub pending_reconnect_endpoint: Option<String>,
    pub retry_attempts: u32,
    pub session_state_consistent: bool,
    incident_log: Vec<String>,
}

impl Default for NetworkFailoverController {
    fn default() -> Self {
        Self {
            policy: FailoverPolicy::default(),
            state: ConnectionState::Discovering,
            active_path_id: None,
            consecutive_poor_windows: 0,
            last_switch_epoch_secs: None,
            awaiting_recovery_verification: false,
            pending_reconnect_endpoint: None,
            retry_attempts: 0,
            session_state_consistent: true,
            incident_log: Vec::new(),
        }
    }
}

const MAX_INCIDENT_LOG_ENTRIES: usize = 128;

impl NetworkFailoverController {
    fn record_incident(&mut self, entry: String) {
        if self.incident_log.len() >= MAX_INCIDENT_LOG_ENTRIES {
            self.incident_log.remove(0);
        }
        self.incident_log.push(entry);
    }

    /// Returns structured connection-transition and recovery incident entries.
    pub fn incident_log(&self) -> &[String] {
        &self.incident_log
    }

    /// Clears transient failure/retry state cleanly when a streaming session terminates.
    pub fn reset_on_session_end(&mut self) {
        self.state = ConnectionState::Discovering;
        self.active_path_id = None;
        self.consecutive_poor_windows = 0;
        self.last_switch_epoch_secs = None;
        self.awaiting_recovery_verification = false;
        self.pending_reconnect_endpoint = None;
        self.retry_attempts = 0;
        self.session_state_consistent = true;
        self.record_incident("[session_end] controller state reset clean".to_string());
    }

    /// Evaluates current and backup network paths with hysteresis and anti-flapping cooldown.
    pub fn evaluate(
        &mut self,
        candidates: &[NetworkPathCandidate],
        metrics: &[PathQualityMetrics],
        now_epoch_secs: u64,
    ) -> FailoverDecision {
        let mut notifications = Vec::new();
        let mut scored: Vec<ScoredPath> = candidates
            .iter()
            .map(|c| {
                let m = metrics.iter().find(|x| x.path_id == c.id);
                score_network_path(c, m)
            })
            .collect();
        scored.sort_by(|a, b| b.score.total_cmp(&a.score));

        if scored.is_empty() || scored.iter().all(|s| !s.candidate.sunshine_reachable) {
            let prev_state = self.state;
            self.state = ConnectionState::ConnectionFailed;
            self.consecutive_poor_windows = 0;
            self.retry_attempts = self.retry_attempts.saturating_add(1);
            self.session_state_consistent = false;
            if prev_state != ConnectionState::ConnectionFailed {
                self.record_incident(format!(
                    "[ts={now_epoch_secs}] CONNECTION_FAILED (prev={prev_state:?}, active={:?}, retry_attempts={})",
                    self.active_path_id, self.retry_attempts
                ));
            }
            notifications.push(
                "No healthy LAN, Ethernet, or trusted private VPN endpoint found for Sunshine."
                    .to_string(),
            );
            return FailoverDecision {
                state: self.state,
                active_path_id: self.active_path_id.clone(),
                recommended_path_id: None,
                recommended_endpoint: None,
                moonlight_reconnect_required: false,
                transparent_roaming_supported: false,
                notifications,
                scored_paths: scored,
            };
        }

        // Initial selection
        if self.active_path_id.is_none() {
            if let Some(best) = scored.iter().find(|s| s.healthy).or_else(|| scored.first()) {
                self.active_path_id = Some(best.candidate.id.clone());
                self.session_state_consistent = best.healthy;
                self.retry_attempts = 0;
                self.state = match best.candidate.kind {
                    PathKind::TrustedVpnOverlay | PathKind::ApprovedRemote => {
                        ConnectionState::VpnAvailable
                    }
                    _ => ConnectionState::LanAvailable,
                };
                self.record_incident(format!(
                    "[ts={now_epoch_secs}] PRIMARY_SELECTED path={} ep={}",
                    best.candidate.id, best.candidate.ip_address
                ));
                notifications.push(format!(
                    "Selected primary endpoint {} ({}) [score {:.1}]",
                    best.candidate.ip_address, best.candidate.adapter_name, best.score
                ));
            }
            let rec_ep = self.active_path_id.as_ref().and_then(|id| {
                scored
                    .iter()
                    .find(|s| &s.candidate.id == id)
                    .map(|s| s.candidate.ip_address.clone())
            });
            return FailoverDecision {
                state: self.state,
                active_path_id: self.active_path_id.clone(),
                recommended_path_id: self.active_path_id.clone(),
                recommended_endpoint: rec_ep,
                moonlight_reconnect_required: false,
                transparent_roaming_supported: false,
                notifications,
                scored_paths: scored,
            };
        }

        let current_id = self.active_path_id.clone().unwrap();
        let current_scored = scored.iter().find(|s| s.candidate.id == current_id);
        let current_healthy = current_scored.is_some_and(|s| s.healthy);
        let current_score = current_scored.map(|s| s.score).unwrap_or(0.0);

        if current_healthy {
            if self.awaiting_recovery_verification {
                self.state = ConnectionState::Recovered;
                self.awaiting_recovery_verification = false;
                self.pending_reconnect_endpoint = None;
                self.retry_attempts = 0;
                self.session_state_consistent = true;
                self.record_incident(format!("[ts={now_epoch_secs}] RECOVERED path={current_id}"));
                notifications.push("Connection recovered and verified healthy.".to_string());
            } else {
                let kind = current_scored.unwrap().candidate.kind;
                let was_inconsistent = !self.session_state_consistent;
                self.pending_reconnect_endpoint = None;
                self.retry_attempts = 0;
                self.session_state_consistent = true;
                self.state = match kind {
                    PathKind::TrustedVpnOverlay | PathKind::ApprovedRemote => {
                        ConnectionState::VpnConnected
                    }
                    _ => ConnectionState::LanConnected,
                };
                if was_inconsistent {
                    self.record_incident(format!(
                        "[ts={now_epoch_secs}] RESTORED path={current_id} state={:?}",
                        self.state
                    ));
                }
            }
            self.consecutive_poor_windows = 0;
            let ep = current_scored.map(|s| s.candidate.ip_address.clone());
            return FailoverDecision {
                state: self.state,
                active_path_id: self.active_path_id.clone(),
                recommended_path_id: self.active_path_id.clone(),
                recommended_endpoint: ep,
                moonlight_reconnect_required: false,
                transparent_roaming_supported: false,
                notifications,
                scored_paths: scored,
            };
        }

        // Current path degraded/lost
        self.consecutive_poor_windows += 1;
        let current_kind = current_scored.map(|s| s.candidate.kind);
        self.state = match current_kind {
            Some(PathKind::TrustedVpnOverlay | PathKind::ApprovedRemote) => {
                ConnectionState::VpnDegraded
            }
            _ => ConnectionState::LanDegraded,
        };
        notifications.push(format!(
            "Current path '{}' degraded ({}/{} consecutive poor windows).",
            current_id, self.consecutive_poor_windows, self.policy.poor_windows_threshold
        ));

        let in_cooldown = self
            .last_switch_epoch_secs
            .is_some_and(|t| now_epoch_secs.saturating_sub(t) < self.policy.cooldown_secs);

        let best_alt = scored.iter().find(|s| {
            s.candidate.id != current_id
                && s.healthy
                && s.score >= current_score + self.policy.min_switch_score_delta
        });

        if self.consecutive_poor_windows >= self.policy.poor_windows_threshold && !in_cooldown {
            if let Some(alt) = best_alt {
                let duplicate_reconnect = self.pending_reconnect_endpoint.as_deref()
                    == Some(alt.candidate.ip_address.as_str());
                self.state = ConnectionState::FailingOver;
                self.active_path_id = Some(alt.candidate.id.clone());
                self.consecutive_poor_windows = 0;
                self.last_switch_epoch_secs = Some(now_epoch_secs);
                // Never claim RECOVERED before the new path verifies active/connected!
                self.awaiting_recovery_verification = true;
                self.session_state_consistent = false;
                self.retry_attempts = self.retry_attempts.saturating_add(1);
                self.pending_reconnect_endpoint = Some(alt.candidate.ip_address.clone());
                if duplicate_reconnect {
                    self.record_incident(format!(
                        "[ts={now_epoch_secs}] DUPLICATE_RECONNECT_SUPPRESSED target={} ({})",
                        alt.candidate.id, alt.candidate.ip_address
                    ));
                    notifications.push(format!(
                        "Suppressed duplicate reconnect prompt for already-pending endpoint {}.",
                        alt.candidate.ip_address
                    ));
                } else {
                    self.record_incident(format!(
                        "[ts={now_epoch_secs}] FAILOVER {current_id} -> {} ({})",
                        alt.candidate.id, alt.candidate.ip_address
                    ));
                    notifications.push(format!(
                        "Alternative connection {} ({}) verified healthier [score {:.1}]. Reconnect Moonlight to {} (external Moonlight Android does not seamlessly switch network interface mid-stream).",
                        alt.candidate.ip_address, alt.candidate.adapter_name, alt.score, alt.candidate.ip_address
                    ));
                }
                return FailoverDecision {
                    state: self.state,
                    active_path_id: self.active_path_id.clone(),
                    recommended_path_id: Some(alt.candidate.id.clone()),
                    recommended_endpoint: Some(alt.candidate.ip_address.clone()),
                    moonlight_reconnect_required: !duplicate_reconnect,
                    transparent_roaming_supported: false,
                    notifications,
                    scored_paths: scored,
                };
            } else {
                notifications.push(
                    "No measurably healthier alternate LAN or trusted VPN path available."
                        .to_string(),
                );
            }
        } else if in_cooldown {
            notifications
                .push("Switch hysteresis cooldown active to prevent route flapping.".to_string());
        }

        FailoverDecision {
            state: self.state,
            active_path_id: self.active_path_id.clone(),
            recommended_path_id: self.active_path_id.clone(),
            recommended_endpoint: current_scored.map(|s| s.candidate.ip_address.clone()),
            moonlight_reconnect_required: false,
            transparent_roaming_supported: false,
            notifications,
            scored_paths: scored,
        }
    }
}

/// Discovers LAN, Ethernet, and Trusted VPN/Overlay interfaces cleanly without public exposure.
pub fn discover_windows_network_paths(is_wifi_24ghz: bool) -> Vec<NetworkPathCandidate> {
    #[cfg(windows)]
    {
        let ps = r#"
$profs = @{}
Get-NetConnectionProfile -ErrorAction SilentlyContinue | ForEach-Object { $profs[$_.InterfaceIndex] = [string]$_.NetworkCategory }
Get-NetAdapter -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' -and $_.InterfaceDescription -notmatch 'Loopback|VirtualBox|VMware|Hyper-V|WSL|Bluetooth|WAN Miniport' } | ForEach-Object {
    $ad = $_
    $ips = Get-NetIPAddress -InterfaceIndex $ad.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue | Where-Object { $_.IPAddress -ne '127.0.0.1' -and $_.IPAddress -notmatch '^169\.254\.' }
    foreach ($a in $ips) {
        $prof = if ($profs.ContainsKey($ad.ifIndex)) { $profs[$ad.ifIndex] } else { 'Unknown' }
        "$($ad.Name)|$($ad.InterfaceDescription)|$($a.IPAddress)|$prof|$($ad.LinkSpeed)"
    }
}
"#;
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", ps])
            .output();
        let Ok(o) = out else {
            return Vec::new();
        };
        let text = String::from_utf8_lossy(&o.stdout);
        let mut results = Vec::new();
        for line in text.lines() {
            let parts: Vec<&str> = line.trim().split('|').collect();
            if parts.len() < 4 {
                continue;
            }
            let name = parts[0].trim();
            let desc = parts[1].trim();
            let ip = parts[2].trim();
            let prof = parts[3].trim();
            let link_str = parts.get(4).copied().unwrap_or("");

            let vpn_provider = detect_vpn_provider(name, desc, ip);
            let kind = if vpn_provider.is_some() {
                PathKind::TrustedVpnOverlay
            } else if name.to_ascii_lowercase().contains("ethernet") {
                PathKind::WiredEthernet
            } else if name.to_ascii_lowercase().contains("wi-fi")
                || desc.to_ascii_lowercase().contains("wireless")
                || desc.to_ascii_lowercase().contains("802.11")
                || is_rfc1918(ip)
            {
                PathKind::DirectLanWifi
            } else {
                continue;
            };

            let reachable = probe_tcp_host_port(ip, 47989) || probe_tcp_host_port(ip, 48010);
            results.push(NetworkPathCandidate {
                id: format!("{}:{}", name, ip),
                adapter_name: name.to_string(),
                kind,
                ip_address: ip.to_string(),
                network_profile: prof.to_string(),
                vpn_provider,
                nominal_link_mbps: parse_link_mbps(link_str),
                is_wifi_24ghz: kind == PathKind::DirectLanWifi && is_wifi_24ghz,
                sunshine_reachable: reachable,
            });
        }
        results
    }
    #[cfg(not(windows))]
    {
        let _ = is_wifi_24ghz;
        Vec::new()
    }
}

pub fn detect_vpn_provider(adapter_name: &str, desc: &str, ip: &str) -> Option<String> {
    let hay = format!("{} {}", adapter_name, desc).to_ascii_lowercase();
    if hay.contains("tailscale") || ip.starts_with("100.") {
        return Some("Tailscale".to_string());
    }
    if hay.contains("wireguard") {
        return Some("WireGuard".to_string());
    }
    if hay.contains("zerotier") {
        return Some("ZeroTier".to_string());
    }
    if hay.contains("vpn") || hay.contains("tap") || hay.contains("tun") {
        return Some("TrustedVPN".to_string());
    }
    None
}

#[cfg(windows)]
fn is_rfc1918(ip: &str) -> bool {
    ip.starts_with("10.")
        || ip.starts_with("192.168.")
        || (ip.starts_with("172.")
            && ip
                .split('.')
                .nth(1)
                .and_then(|o| o.parse::<u8>().ok())
                .is_some_and(|n| (16..=31).contains(&n)))
}

#[cfg(windows)]
fn parse_link_mbps(s: &str) -> Option<f32> {
    let mut parts = s.split_whitespace();
    let val = parts.next()?.parse::<f32>().ok()?;
    let unit = parts.next()?.to_ascii_lowercase();
    if unit.starts_with("gbps") {
        Some(val * 1000.0)
    } else if unit.starts_with("mbps") {
        Some(val)
    } else {
        None
    }
}

#[cfg(windows)]
fn probe_tcp_host_port(ip: &str, port: u16) -> bool {
    let Ok(addr) = format!("{ip}:{port}").parse::<std::net::SocketAddr>() else {
        return false;
    };
    std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(80)).is_ok()
}
