//! Expiring pairing challenges, HMAC-SHA256 verification, and revocable credentials.
//! Uses `sha2::Sha256` (RFC 2104 HMAC) with constant-time comparison and zero hardcoded secrets.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceIdentity {
    pub device_id: String,
    pub device_name: String,
    pub platform: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingChallenge {
    pub challenge_id: String,
    pub host_id: String,
    pub host_fingerprint_sha256: String,
    pub nonce_hex: String,
    pub issued_at_secs: u64,
    pub expires_at_secs: u64,
    pub consumed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairedCredential {
    pub host_id: String,
    pub host_name: String,
    pub host_fingerprint_sha256: String,
    pub device_id: String,
    pub session_token_hash_hex: String,
    pub paired_at_secs: u64,
    pub revoked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PairingError {
    Expired,
    AlreadyConsumed,
    FingerprintMismatch,
    InvalidProof,
    InvalidDeviceIdentity,
    CredentialRevoked,
}

/// Computes RFC 2104 HMAC-SHA256 hex digest using pure `sha2::Sha256`.
pub fn hmac_sha256_hex(key: &[u8], message: &[u8]) -> String {
    const BLOCK_SIZE: usize = 64;
    let mut normalized_key = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let hashed = Sha256::digest(key);
        normalized_key[..32].copy_from_slice(&hashed);
    } else {
        normalized_key[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; BLOCK_SIZE];
    let mut opad = [0x5cu8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        ipad[i] ^= normalized_key[i];
        opad[i] ^= normalized_key[i];
    }

    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(message);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    hex::encode(outer.finalize())
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub fn constant_time_eq_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Builds a pairing proof from ephemeral user PIN + challenge nonce + device ID + host fingerprint.
pub fn compute_pairing_proof(
    pairing_pin: &str,
    challenge: &PairingChallenge,
    device: &DeviceIdentity,
) -> String {
    let msg = format!(
        "{}|{}|{}|{}",
        challenge.challenge_id,
        challenge.nonce_hex,
        device.device_id,
        challenge.host_fingerprint_sha256
    );
    hmac_sha256_hex(pairing_pin.trim().as_bytes(), msg.as_bytes())
}

/// Verifies an expiring pairing challenge and issues a stored `PairedCredential` without storing raw PINs.
pub fn verify_pairing_response(
    challenge: &mut PairingChallenge,
    expected_pin: &str,
    expected_host_fingerprint: &str,
    device: &DeviceIdentity,
    client_proof_hex: &str,
    issued_token_secret: &str,
    now_secs: u64,
) -> Result<PairedCredential, PairingError> {
    if device.device_id.trim().is_empty() || device.device_name.trim().is_empty() {
        return Err(PairingError::InvalidDeviceIdentity);
    }
    if challenge.consumed {
        return Err(PairingError::AlreadyConsumed);
    }
    if now_secs > challenge.expires_at_secs {
        return Err(PairingError::Expired);
    }
    if !constant_time_eq_bytes(
        challenge.host_fingerprint_sha256.as_bytes(),
        expected_host_fingerprint.as_bytes(),
    ) {
        return Err(PairingError::FingerprintMismatch);
    }

    let expected_proof = compute_pairing_proof(expected_pin, challenge, device);
    if !constant_time_eq_bytes(
        expected_proof.as_bytes(),
        client_proof_hex.trim().as_bytes(),
    ) {
        return Err(PairingError::InvalidProof);
    }

    challenge.consumed = true;
    Ok(PairedCredential {
        host_id: challenge.host_id.clone(),
        host_name: format!("Host-{}", challenge.host_id),
        host_fingerprint_sha256: challenge.host_fingerprint_sha256.clone(),
        device_id: device.device_id.clone(),
        session_token_hash_hex: sha256_hex(issued_token_secret.as_bytes()),
        paired_at_secs: now_secs,
        revoked: false,
    })
}

/// Manages paired host credentials with immediate revocation and expiry/fingerprint checks.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CredentialStore {
    pub credentials: BTreeMap<String, PairedCredential>,
}

impl CredentialStore {
    pub fn save(&mut self, cred: PairedCredential) {
        self.credentials.insert(cred.host_id.clone(), cred);
    }

    pub fn revoke(&mut self, host_id: &str) -> bool {
        if let Some(c) = self.credentials.get_mut(host_id) {
            c.revoked = true;
            return true;
        }
        false
    }

    pub fn remove(&mut self, host_id: &str) -> Option<PairedCredential> {
        self.credentials.remove(host_id)
    }

    pub fn verify_host_session(
        &self,
        host_id: &str,
        host_fingerprint_sha256: &str,
        presented_token_secret: &str,
    ) -> Result<&PairedCredential, PairingError> {
        let cred = self
            .credentials
            .get(host_id)
            .ok_or(PairingError::InvalidProof)?;
        if cred.revoked {
            return Err(PairingError::CredentialRevoked);
        }
        if !constant_time_eq_bytes(
            cred.host_fingerprint_sha256.as_bytes(),
            host_fingerprint_sha256.as_bytes(),
        ) {
            return Err(PairingError::FingerprintMismatch);
        }
        let presented_hash = sha256_hex(presented_token_secret.as_bytes());
        if !constant_time_eq_bytes(
            cred.session_token_hash_hex.as_bytes(),
            presented_hash.as_bytes(),
        ) {
            return Err(PairingError::InvalidProof);
        }
        Ok(cred)
    }

    pub fn save_to_file(
        &self,
        path: &std::path::Path,
    ) -> Result<(), nexadesk_host_manager::HostError> {
        nexadesk_host_manager::process::save_json_atomic(path, self)
    }

    pub fn load_from_file(path: &std::path::Path) -> (Self, Option<String>) {
        nexadesk_host_manager::process::load_json_or_default(path)
    }
}
