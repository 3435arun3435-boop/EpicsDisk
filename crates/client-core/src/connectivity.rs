//! Phase 6 Unified Connectivity, Trusted Device Registry, QR Pairing,
//! Folder-Scoped File Transfer, Opt-In Clipboard, and Confirmation-Gated Power Actions.
//! Zero hardcoded secrets, zero unauthenticated operations, zero automatic firewall edits.

use crate::discovery::validate_target_ipv4;
use crate::pairing::{constant_time_eq_bytes, sha256_hex};
use nexadesk_host_manager::process::{load_json_or_default, save_json_atomic};
use nexadesk_host_manager::HostError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

const MAX_CLIPBOARD_BYTES: usize = 256 * 1024;
const POWER_CONFIRM_TTL_SECS: u64 = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectivityError {
    InvalidQrPayload(String),
    ChallengeExpired,
    SecretLeakDisallowed,
    DeviceRevokedOrExpired,
    PermissionDenied,
    PathOutsideGrantedFolders,
    IntegrityMismatch,
    PayloadTooLarge,
    InvalidOrUsedConfirmation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtendedSessionPermissions {
    pub view: bool,
    pub input: bool,
    pub audio: bool,
    pub files: bool,
    pub clipboard: bool,
    pub gamepad: bool,
    pub system_actions: bool,
}

impl Default for ExtendedSessionPermissions {
    fn default() -> Self {
        Self {
            view: true,
            input: false,
            audio: true,
            files: false,
            clipboard: false,
            gamepad: false,
            system_actions: false,
        }
    }
}

/// Non-secret QR pairing descriptor (`nexadesk-pair://v1?...`).
/// Never carries raw PINs, private keys, or session secrets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrPairingPayload {
    pub host_id: String,
    pub host_name: String,
    pub lan_ip: String,
    pub host_fingerprint_sha256: String,
    pub challenge_id: String,
    pub nonce_hex: String,
    pub expires_at_secs: u64,
}

impl QrPairingPayload {
    pub fn validate(&self, now_secs: Option<u64>) -> Result<(), ConnectivityError> {
        if self.host_id.trim().is_empty()
            || self.host_name.trim().is_empty()
            || self.challenge_id.trim().is_empty()
            || self.nonce_hex.trim().is_empty()
        {
            return Err(ConnectivityError::InvalidQrPayload(
                "Missing required QR pairing identifier".to_string(),
            ));
        }
        if self.host_fingerprint_sha256.len() != 64
            || !self
                .host_fingerprint_sha256
                .chars()
                .all(|c| c.is_ascii_hexdigit())
        {
            return Err(ConnectivityError::InvalidQrPayload(
                "Invalid host_fingerprint_sha256".to_string(),
            ));
        }
        validate_target_ipv4(&self.lan_ip, false)
            .map_err(|e| ConnectivityError::InvalidQrPayload(format!("Disallowed IP: {e:?}")))?;
        if let Some(now) = now_secs {
            if now > self.expires_at_secs {
                return Err(ConnectivityError::ChallengeExpired);
            }
        }
        Ok(())
    }

    pub fn to_pairing_uri(&self) -> Result<String, ConnectivityError> {
        self.validate(None)?;
        Ok(format!(
            "nexadesk-pair://v1?host_id={}&host_name={}&ip={}&fp={}&challenge_id={}&nonce={}&exp={}",
            url_encode_minimal(&self.host_id),
            url_encode_minimal(&self.host_name),
            self.lan_ip.trim(),
            self.host_fingerprint_sha256.to_ascii_lowercase(),
            url_encode_minimal(&self.challenge_id),
            url_encode_minimal(&self.nonce_hex),
            self.expires_at_secs
        ))
    }

    pub fn parse_pairing_uri(uri: &str, now_secs: u64) -> Result<Self, ConnectivityError> {
        let lower = uri.to_ascii_lowercase();
        if lower.contains("pin=")
            || lower.contains("secret=")
            || lower.contains("token=")
            || lower.contains("private_key=")
        {
            return Err(ConnectivityError::SecretLeakDisallowed);
        }
        let body = uri
            .strip_prefix("nexadesk-pair://v1?")
            .ok_or_else(|| ConnectivityError::InvalidQrPayload("Unsupported scheme".to_string()))?;

        let mut map = BTreeMap::new();
        for pair in body.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                map.insert(k, url_decode_minimal(v)?);
            }
        }
        let get_req = |key: &str| -> Result<String, ConnectivityError> {
            map.get(key)
                .cloned()
                .ok_or_else(|| ConnectivityError::InvalidQrPayload(format!("Missing {key}")))
        };
        let exp = get_req("exp")?
            .parse::<u64>()
            .map_err(|_| ConnectivityError::InvalidQrPayload("Bad exp timestamp".to_string()))?;
        let payload = Self {
            host_id: get_req("host_id")?,
            host_name: get_req("host_name")?,
            lan_ip: get_req("ip")?,
            host_fingerprint_sha256: get_req("fp")?,
            challenge_id: get_req("challenge_id")?,
            nonce_hex: get_req("nonce")?,
            expires_at_secs: exp,
        };
        payload.validate(Some(now_secs))?;
        Ok(payload)
    }
}

fn url_encode_minimal(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn url_decode_minimal(input: &str) -> Result<String, ConnectivityError> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(ConnectivityError::InvalidQrPayload(
                    "Truncated percent escape".to_string(),
                ));
            }
            let h = std::str::from_utf8(&bytes[i + 1..i + 3])
                .map_err(|_| ConnectivityError::InvalidQrPayload("Bad UTF-8 escape".to_string()))?;
            let val = u8::from_str_radix(h, 16)
                .map_err(|_| ConnectivityError::InvalidQrPayload("Bad hex escape".to_string()))?;
            out.push(val);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out)
        .map_err(|_| ConnectivityError::InvalidQrPayload("Non-UTF8 param".to_string()))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustedDeviceRecord {
    pub device_id: String,
    pub device_name: String,
    pub platform: String,
    pub host_id: String,
    pub paired_at_secs: u64,
    pub last_seen_secs: u64,
    pub expires_at_secs: Option<u64>,
    pub revoked: bool,
    pub permissions: ExtendedSessionPermissions,
    pub allowed_folders: Vec<PathBuf>,
}

/// Persistent Phase 6 device trust, permission, and explicit folder-grant registry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustedDeviceRegistry {
    pub devices: BTreeMap<String, TrustedDeviceRecord>,
}

impl TrustedDeviceRegistry {
    pub fn register(&mut self, record: TrustedDeviceRecord) {
        self.devices.insert(record.device_id.clone(), record);
    }

    pub fn revoke_device(&mut self, device_id: &str) -> bool {
        if let Some(d) = self.devices.get_mut(device_id) {
            d.revoked = true;
            d.allowed_folders.clear();
            return true;
        }
        false
    }

    pub fn active_device(
        &self,
        device_id: &str,
        now_secs: u64,
    ) -> Result<&TrustedDeviceRecord, ConnectivityError> {
        let dev = self
            .devices
            .get(device_id)
            .ok_or(ConnectivityError::DeviceRevokedOrExpired)?;
        if dev.revoked || dev.expires_at_secs.is_some_and(|exp| now_secs > exp) {
            return Err(ConnectivityError::DeviceRevokedOrExpired);
        }
        Ok(dev)
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), HostError> {
        save_json_atomic(path, self)
    }

    pub fn load_from_file(path: &Path) -> (Self, Option<String>) {
        load_json_or_default(path)
    }
}

/// Enforces explicit granted folder boundaries (traversal-safe) and SHA-256 payload integrity.
pub struct FileTransferAuthorizer;

impl FileTransferAuthorizer {
    pub fn authorize_path(
        registry: &TrustedDeviceRegistry,
        device_id: &str,
        requested_path: &Path,
        now_secs: u64,
    ) -> Result<PathBuf, ConnectivityError> {
        let dev = registry.active_device(device_id, now_secs)?;
        if !dev.permissions.files {
            return Err(ConnectivityError::PermissionDenied);
        }
        let norm_req = lexical_normalize_path(requested_path)
            .ok_or(ConnectivityError::PathOutsideGrantedFolders)?;
        for folder in &dev.allowed_folders {
            if let Some(norm_root) = lexical_normalize_path(folder) {
                if norm_req.starts_with(&norm_root) {
                    return Ok(norm_req);
                }
            }
        }
        Err(ConnectivityError::PathOutsideGrantedFolders)
    }

    pub fn verify_file_sha256(
        bytes: &[u8],
        expected_sha256_hex: &str,
    ) -> Result<(), ConnectivityError> {
        let actual = sha256_hex(bytes);
        let expected = expected_sha256_hex.trim().to_ascii_lowercase();
        if expected.len() != 64 || !constant_time_eq_bytes(actual.as_bytes(), expected.as_bytes()) {
            return Err(ConnectivityError::IntegrityMismatch);
        }
        Ok(())
    }
}

fn lexical_normalize_path(path: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Prefix(p) => out.push(p.as_os_str()),
            Component::RootDir => out.push(comp.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                // Disallow walking past root or un-canonicalized traversal tricks
                if !out.pop() {
                    return None;
                }
                return None;
            }
            Component::Normal(seg) => out.push(seg),
        }
    }
    Some(out)
}

/// Opt-in clipboard sync gate (never silently reads clipboard when opt-in or device permission is false).
#[derive(Debug, Default)]
pub struct ClipboardSyncGate {
    pub opt_in_enabled: bool,
}

impl ClipboardSyncGate {
    pub fn authorize_sync(
        &self,
        registry: &TrustedDeviceRegistry,
        device_id: &str,
        text: &str,
        now_secs: u64,
    ) -> Result<(), ConnectivityError> {
        if !self.opt_in_enabled {
            return Err(ConnectivityError::PermissionDenied);
        }
        let dev = registry.active_device(device_id, now_secs)?;
        if !dev.permissions.clipboard {
            return Err(ConnectivityError::PermissionDenied);
        }
        if text.len() > MAX_CLIPBOARD_BYTES {
            return Err(ConnectivityError::PayloadTooLarge);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerActionKind {
    Sleep,
    RestartHost,
    ShutdownHost,
}

#[derive(Debug, Clone)]
struct PendingPowerToken {
    device_id: String,
    action: PowerActionKind,
    expires_at_secs: u64,
}

/// Allowlisted power-action gate requiring `system_actions` permission + explicit expiring confirmation.
#[derive(Debug, Default)]
pub struct PowerActionController {
    seq: u64,
    pending: BTreeMap<String, PendingPowerToken>,
}

impl PowerActionController {
    pub fn request_confirmation(
        &mut self,
        registry: &TrustedDeviceRegistry,
        device_id: &str,
        action: PowerActionKind,
        now_secs: u64,
    ) -> Result<String, ConnectivityError> {
        let dev = registry.active_device(device_id, now_secs)?;
        if !dev.permissions.system_actions {
            return Err(ConnectivityError::PermissionDenied);
        }
        self.seq = self.seq.saturating_add(1);
        let token = format!("pwr-{}-{}", now_secs, self.seq);
        self.pending.insert(
            token.clone(),
            PendingPowerToken {
                device_id: device_id.to_string(),
                action,
                expires_at_secs: now_secs + POWER_CONFIRM_TTL_SECS,
            },
        );
        Ok(token)
    }

    pub fn confirm_and_authorize(
        &mut self,
        registry: &TrustedDeviceRegistry,
        device_id: &str,
        token: &str,
        now_secs: u64,
    ) -> Result<PowerActionKind, ConnectivityError> {
        let dev = registry.active_device(device_id, now_secs)?;
        if !dev.permissions.system_actions {
            return Err(ConnectivityError::PermissionDenied);
        }
        let entry = self
            .pending
            .remove(token)
            .ok_or(ConnectivityError::InvalidOrUsedConfirmation)?;
        if entry.device_id != device_id || now_secs > entry.expires_at_secs {
            return Err(ConnectivityError::InvalidOrUsedConfirmation);
        }
        Ok(entry.action)
    }
}
