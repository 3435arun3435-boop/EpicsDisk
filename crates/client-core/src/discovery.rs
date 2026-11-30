//! LAN/VPN host discovery records, IP validation, and diagnostics (`Phase 4`).

use serde::{Deserialize, Serialize};
use std::net::Ipv4Addr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverySource {
    MdnsNsd,
    ManualIp,
    TrustedVpn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredHost {
    pub host_id: String,
    pub display_name: String,
    pub ip_address: String,
    pub sunshine_port: u16,
    pub host_fingerprint_sha256: String,
    pub source: DiscoverySource,
    pub reachable: bool,
    pub diagnostic: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiscoveryError {
    EmptyAddress,
    WildcardDisallowed,
    LoopbackDisallowedForRemoteClient,
    InvalidIpv4(String),
    PublicInternetRequiresExplicitApproval(String),
}

/// Validates and classifies client target host endpoints (never accepts `0.0.0.0`).
pub fn validate_target_ipv4(
    ip_str: &str,
    allow_approved_vpn_or_remote: bool,
) -> Result<Ipv4Addr, DiscoveryError> {
    let trimmed = ip_str.trim();
    if trimmed.is_empty() {
        return Err(DiscoveryError::EmptyAddress);
    }
    let ip: Ipv4Addr = trimmed
        .parse()
        .map_err(|_| DiscoveryError::InvalidIpv4(trimmed.to_string()))?;
    if ip.is_unspecified() {
        return Err(DiscoveryError::WildcardDisallowed);
    }
    if ip.is_loopback() {
        return Err(DiscoveryError::LoopbackDisallowedForRemoteClient);
    }
    if is_private_lan_or_trusted_cgnat(ip) {
        return Ok(ip);
    }
    if allow_approved_vpn_or_remote {
        return Ok(ip);
    }
    Err(DiscoveryError::PublicInternetRequiresExplicitApproval(
        trimmed.to_string(),
    ))
}

pub fn is_private_lan_or_trusted_cgnat(ip: Ipv4Addr) -> bool {
    let oct = ip.octets();
    ip.is_private() || (oct[0] == 100 && (64..=127).contains(&oct[1]))
}
