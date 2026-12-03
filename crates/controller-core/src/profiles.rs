//! Versioned per-device button mapping and calibration profiles with v1->v2 migration (`Phase 5.4`).

use crate::model::{ControllerDescriptor, ControllerProfileKind, NormalizedButton};
use crate::normalization::StickCalibration;
use nexadesk_host_manager::process::{load_json_or_default, save_json_atomic};
use nexadesk_host_manager::HostError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const CURRENT_PROFILE_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControllerProfileV1 {
    pub profile_id: String,
    pub vendor_id: Option<u16>,
    pub product_id: Option<u16>,
    pub deadzone: f32,
    pub remap: BTreeMap<NormalizedButton, NormalizedButton>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControllerMappingProfile {
    pub schema_version: u32,
    pub profile_id: String,
    pub display_label: String,
    pub vendor_id: Option<u16>,
    pub product_id: Option<u16>,
    pub expected_kind: ControllerProfileKind,
    pub calibration: StickCalibration,
    pub button_remap: BTreeMap<NormalizedButton, NormalizedButton>,
    pub game_scope: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    EmptyProfileId,
    DeviceMismatch,
    InvalidJson(String),
}

impl ControllerMappingProfile {
    pub fn default_for_descriptor(desc: &ControllerDescriptor) -> Self {
        Self {
            schema_version: CURRENT_PROFILE_SCHEMA_VERSION,
            profile_id: format!(
                "{:?}:{}:{}",
                desc.profile_kind,
                desc.vendor_id.unwrap_or(0),
                desc.product_id.unwrap_or(0)
            ),
            display_label: desc.display_name.clone(),
            vendor_id: desc.vendor_id,
            product_id: desc.product_id,
            expected_kind: desc.profile_kind,
            calibration: StickCalibration::default(),
            button_remap: BTreeMap::new(),
            game_scope: None,
        }
    }

    /// Ensures a stored profile matches the target device (never applies to unrelated VID/PID/kind).
    pub fn matches_descriptor(&self, desc: &ControllerDescriptor) -> bool {
        if self.expected_kind != desc.profile_kind {
            return false;
        }
        if let (Some(pv), Some(dv)) = (self.vendor_id, desc.vendor_id) {
            if pv != dv {
                return false;
            }
        } else if self.vendor_id.is_some() != desc.vendor_id.is_some() {
            return false;
        }
        if let (Some(pp), Some(dp)) = (self.product_id, desc.product_id) {
            if pp != dp {
                return false;
            }
        } else if self.product_id.is_some() != desc.product_id.is_some() {
            return false;
        }
        true
    }

    pub fn restore_defaults(&mut self) {
        self.calibration = StickCalibration::default();
        self.button_remap.clear();
    }

    pub fn validate(&self) -> Result<(), ProfileError> {
        if self.profile_id.trim().is_empty() {
            return Err(ProfileError::EmptyProfileId);
        }
        Ok(())
    }
}

/// Migrates a legacy v1 JSON profile to v2 cleanly while preserving dead-zone and remaps.
pub fn migrate_profile_from_json(
    raw_json: &str,
    expected_kind: ControllerProfileKind,
) -> Result<ControllerMappingProfile, ProfileError> {
    let val: serde_json::Value =
        serde_json::from_str(raw_json).map_err(|e| ProfileError::InvalidJson(e.to_string()))?;
    let ver = val.get("schema_version").and_then(|v| v.as_u64());
    if ver == Some(CURRENT_PROFILE_SCHEMA_VERSION as u64) {
        let parsed: ControllerMappingProfile =
            serde_json::from_value(val).map_err(|e| ProfileError::InvalidJson(e.to_string()))?;
        parsed.validate()?;
        return Ok(parsed);
    }

    let v1: ControllerProfileV1 =
        serde_json::from_value(val).map_err(|e| ProfileError::InvalidJson(e.to_string()))?;
    let cal = StickCalibration {
        inner_deadzone: v1.deadzone,
        ..Default::default()
    };
    let migrated = ControllerMappingProfile {
        schema_version: CURRENT_PROFILE_SCHEMA_VERSION,
        profile_id: v1.profile_id,
        display_label: "Migrated v1 Profile".to_string(),
        vendor_id: v1.vendor_id,
        product_id: v1.product_id,
        expected_kind,
        calibration: cal.sanitized(),
        button_remap: v1.remap,
        game_scope: None,
    };
    migrated.validate()?;
    Ok(migrated)
}

/// Persistent per-device profile repository keyed by VID/PID/profile_kind (never hardware serials).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ControllerProfileStore {
    pub profiles: BTreeMap<String, ControllerMappingProfile>,
}

impl ControllerProfileStore {
    pub fn descriptor_key(desc: &ControllerDescriptor) -> String {
        format!(
            "{:?}:{}:{}",
            desc.profile_kind,
            desc.vendor_id.unwrap_or(0),
            desc.product_id.unwrap_or(0)
        )
    }

    pub fn upsert_for_descriptor(
        &mut self,
        desc: &ControllerDescriptor,
        profile: ControllerMappingProfile,
    ) -> Result<(), ProfileError> {
        profile.validate()?;
        if !profile.matches_descriptor(desc) {
            return Err(ProfileError::DeviceMismatch);
        }
        self.profiles.insert(Self::descriptor_key(desc), profile);
        Ok(())
    }

    pub fn matching_profile(
        &self,
        desc: &ControllerDescriptor,
    ) -> Option<&ControllerMappingProfile> {
        self.profiles
            .get(&Self::descriptor_key(desc))
            .filter(|p| p.matches_descriptor(desc))
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), HostError> {
        save_json_atomic(path, self)
    }

    pub fn load_from_file(path: &Path) -> (Self, Option<String>) {
        load_json_or_default(path)
    }
}
