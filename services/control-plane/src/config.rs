use crate::error::{ControlPlaneError, ControlPlaneErrorCode};
use nexadesk_client_core::sha256_hex;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::PathBuf;

pub const PROTOCOL_VERSION: &str = "1.0";
pub const DEFAULT_MAX_REQUEST_BYTES: usize = 512 * 1024;
pub const DEFAULT_MAX_TRANSFER_BYTES: u64 = 64 * 1024 * 1024;
pub const DEFAULT_REQUEST_TIMEOUT_MS: u64 = 15_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TlsConfig {
    pub cert_pem_path: PathBuf,
    pub key_pem_path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlPlaneConfig {
    pub host_id: String,
    pub host_name: String,
    pub host_fingerprint_sha256: String,
    pub lan_advertise_ip: String,
    pub bind_addr: SocketAddr,
    pub allow_wildcard_bind: bool,
    pub tls: Option<TlsConfig>,
    pub db_path: PathBuf,
    pub file_staging_dir: PathBuf,
    pub allowed_transfer_roots: Vec<PathBuf>,
    pub admin_token_sha256_hex: String,
    pub max_request_bytes: usize,
    pub max_transfer_bytes: u64,
    pub request_timeout_ms: u64,
    pub rate_limit_max_per_window: u32,
    pub rate_limit_window_secs: u64,
    pub session_ttl_secs: u64,
    pub pairing_challenge_ttl_secs: u64,
    pub power_confirm_ttl_secs: u64,
    pub clipboard_opt_in_enabled: bool,
}

impl ControlPlaneConfig {
    /// Deterministic configuration constructor for automated integration tests.
    /// Never uses a hardcoded default in production binaries (`from_env_or_args` generates CSPRNG/reads env).
    pub fn for_testing(db_path: PathBuf, file_staging_dir: PathBuf, raw_admin_token: &str) -> Self {
        Self {
            host_id: "nexadesk-win-test".to_string(),
            host_name: "NEXADESK-WIN-TEST".to_string(),
            host_fingerprint_sha256: sha256_hex(b"nexadesk-test-host-tls-cert"),
            lan_advertise_ip: "10.179.80.12".to_string(),
            bind_addr: "127.0.0.1:0".parse().expect("valid loopback addr"),
            allow_wildcard_bind: false,
            tls: None,
            db_path,
            file_staging_dir,
            allowed_transfer_roots: Vec::new(),
            admin_token_sha256_hex: sha256_hex(raw_admin_token.as_bytes()),
            max_request_bytes: DEFAULT_MAX_REQUEST_BYTES,
            max_transfer_bytes: DEFAULT_MAX_TRANSFER_BYTES,
            request_timeout_ms: DEFAULT_REQUEST_TIMEOUT_MS,
            rate_limit_max_per_window: 120,
            rate_limit_window_secs: 60,
            session_ttl_secs: 3600,
            pairing_challenge_ttl_secs: 120,
            power_confirm_ttl_secs: 60,
            clipboard_opt_in_enabled: false,
        }
    }

    /// Loads runtime configuration cleanly from environment variables, generating an ephemeral
    /// host admin token if `NEXADESK_CONTROL_PLANE_ADMIN_TOKEN` is unset (returns generated token once).
    pub fn from_env() -> Result<(Self, Option<String>), ControlPlaneError> {
        let data_dir = std::env::var("NEXADESK_CONTROL_PLANE_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("./data/control-plane"));
        let bind_raw = std::env::var("NEXADESK_CONTROL_PLANE_BIND")
            .unwrap_or_else(|_| "127.0.0.1:8743".to_string());
        let bind_addr: SocketAddr = bind_raw.parse().map_err(|e| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::InvalidConfig,
                format!("Invalid NEXADESK_CONTROL_PLANE_BIND '{bind_raw}': {e}"),
            )
        })?;

        let (admin_hash, generated_token) =
            match std::env::var("NEXADESK_CONTROL_PLANE_ADMIN_TOKEN") {
                Ok(raw) if raw.trim().len() >= 16 => (sha256_hex(raw.trim().as_bytes()), None),
                Ok(_) => {
                    return Err(ControlPlaneError::new(
                        ControlPlaneErrorCode::InvalidConfig,
                        "NEXADESK_CONTROL_PLANE_ADMIN_TOKEN must be at least 16 characters",
                    ))
                }
                Err(_) => {
                    let tok = generate_random_hex(32)?;
                    let h = sha256_hex(tok.as_bytes());
                    (h, Some(tok))
                }
            };

        let tls = match (
            std::env::var("NEXADESK_CONTROL_PLANE_TLS_CERT").ok(),
            std::env::var("NEXADESK_CONTROL_PLANE_TLS_KEY").ok(),
        ) {
            (Some(c), Some(k)) if !c.trim().is_empty() && !k.trim().is_empty() => {
                Some(TlsConfig {
                    cert_pem_path: PathBuf::from(c),
                    key_pem_path: PathBuf::from(k),
                })
            }
            (None, None) => None,
            _ => {
                return Err(ControlPlaneError::new(
                    ControlPlaneErrorCode::InvalidConfig,
                    "Both NEXADESK_CONTROL_PLANE_TLS_CERT and NEXADESK_CONTROL_PLANE_TLS_KEY must be set together",
                ))
            }
        };

        let host_id = std::env::var("NEXADESK_CONTROL_PLANE_HOST_ID")
            .unwrap_or_else(|_| "nexadesk-win-host".to_string());
        let host_name = std::env::var("NEXADESK_CONTROL_PLANE_HOST_NAME")
            .unwrap_or_else(|_| "NEXADESK-HOST".to_string());
        let lan_ip = std::env::var("NEXADESK_CONTROL_PLANE_LAN_IP")
            .unwrap_or_else(|_| "127.0.0.1".to_string());
        let fp = std::env::var("NEXADESK_CONTROL_PLANE_HOST_FINGERPRINT")
            .unwrap_or_else(|_| sha256_hex(host_id.as_bytes()));

        let cfg = Self {
            host_id,
            host_name,
            host_fingerprint_sha256: fp,
            lan_advertise_ip: lan_ip,
            bind_addr,
            allow_wildcard_bind: false,
            tls,
            db_path: data_dir.join("control_plane.sqlite"),
            file_staging_dir: data_dir.join("staging"),
            allowed_transfer_roots: Vec::new(),
            admin_token_sha256_hex: admin_hash,
            max_request_bytes: DEFAULT_MAX_REQUEST_BYTES,
            max_transfer_bytes: DEFAULT_MAX_TRANSFER_BYTES,
            request_timeout_ms: DEFAULT_REQUEST_TIMEOUT_MS,
            rate_limit_max_per_window: 120,
            rate_limit_window_secs: 60,
            session_ttl_secs: 3600,
            pairing_challenge_ttl_secs: 120,
            power_confirm_ttl_secs: 60,
            clipboard_opt_in_enabled: false,
        };
        cfg.validate()?;
        Ok((cfg, generated_token))
    }

    /// Validates all security, networking, size, and timeout bounds strictly.
    pub fn validate(&self) -> Result<(), ControlPlaneError> {
        if self.host_id.trim().is_empty() || self.host_name.trim().is_empty() {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::InvalidConfig,
                "host_id and host_name must be non-empty",
            ));
        }
        if !is_sha256_hex(&self.host_fingerprint_sha256) {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::InvalidConfig,
                "host_fingerprint_sha256 must be 64 hexadecimal characters",
            ));
        }
        if !is_sha256_hex(&self.admin_token_sha256_hex) {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::InvalidConfig,
                "admin_token_sha256_hex must be a 64-character SHA-256 hex digest",
            ));
        }
        if self.bind_addr.ip().is_unspecified() && !self.allow_wildcard_bind {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::InvalidConfig,
                "Binding to wildcard address (0.0.0.0 / ::) is disallowed unless explicitly opted in",
            ));
        }
        if !self.bind_addr.ip().is_loopback() && self.tls.is_none() {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::InvalidConfig,
                "Non-loopback network binding requires TLS certificates to be configured",
            ));
        }
        if self.max_request_bytes == 0 || self.max_request_bytes > 16 * 1024 * 1024 {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::InvalidConfig,
                "max_request_bytes must be within 1..=16 MiB",
            ));
        }
        if self.max_transfer_bytes == 0
            || self.request_timeout_ms == 0
            || self.rate_limit_max_per_window == 0
            || self.rate_limit_window_secs == 0
            || self.session_ttl_secs == 0
            || self.pairing_challenge_ttl_secs == 0
            || self.power_confirm_ttl_secs == 0
        {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::InvalidConfig,
                "Rate limits, transfer caps, timeouts, and TTL values must be greater than zero",
            ));
        }
        Ok(())
    }
}

pub fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// Cryptographically secure random lowercase hex string using OS CSPRNG.
pub fn generate_random_hex(num_bytes: usize) -> Result<String, ControlPlaneError> {
    let mut buf = vec![0u8; num_bytes];
    getrandom::fill(&mut buf).map_err(|e| {
        ControlPlaneError::new(
            ControlPlaneErrorCode::InternalError,
            format!("OS CSPRNG failure: {e}"),
        )
    })?;
    Ok(hex::encode(buf))
}

/// Generates a 6-digit numeric pairing PIN using OS CSPRNG with rejection sampling to avoid modulo bias.
pub fn generate_pairing_pin_6() -> Result<String, ControlPlaneError> {
    loop {
        let mut buf = [0u8; 4];
        getrandom::fill(&mut buf).map_err(|e| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::InternalError,
                format!("OS CSPRNG failure: {e}"),
            )
        })?;
        let raw = u32::from_be_bytes(buf);
        let limit = (u32::MAX / 1_000_000) * 1_000_000;
        if raw < limit {
            return Ok(format!("{:06}", raw % 1_000_000));
        }
    }
}
