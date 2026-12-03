//! Mode selection precedence and adaptive client UI defaults (`Phase 4`).

use nexadesk_host_manager::EngineMode;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientDeviceClass {
    AndroidPhone,
    AndroidTablet,
    MacOsDesktop,
    WindowsDesktop,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeSelectionInput {
    pub device_id: String,
    pub device_class: ClientDeviceClass,
    pub has_touch: bool,
    pub has_hardware_keyboard: bool,
    pub has_pointer: bool,
    pub controller_connected: bool,
    pub active_session_mode: Option<EngineMode>,
    pub user_manual_override: Option<EngineMode>,
}

/// Persists per-device preferred modes without forcing global overrides.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreferredModeStore {
    pub preferences: BTreeMap<String, EngineMode>,
}

impl PreferredModeStore {
    pub fn set_preference(&mut self, device_id: impl Into<String>, mode: EngineMode) {
        self.preferences.insert(device_id.into(), mode);
    }

    pub fn get_preference(&self, device_id: &str) -> Option<EngineMode> {
        self.preferences.get(device_id).copied()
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

/// Evaluates effective mode using Phase 1/4 precedence:
/// 1. Explicit user manual override -> 2. Saved per-device preference ->
/// 3. Active session mode -> 4. Form factor / input capabilities -> 5. Platform default.
pub fn resolve_client_mode(input: &ModeSelectionInput, store: &PreferredModeStore) -> EngineMode {
    if let Some(manual) = input.user_manual_override {
        return manual;
    }
    if let Some(saved) = store.get_preference(&input.device_id) {
        return saved;
    }
    if let Some(active) = input.active_session_mode {
        return active;
    }
    match input.device_class {
        ClientDeviceClass::AndroidPhone => {
            if input.has_hardware_keyboard && input.has_pointer && !input.controller_connected {
                EngineMode::Desktop
            } else {
                EngineMode::Gaming
            }
        }
        ClientDeviceClass::AndroidTablet => {
            if input.controller_connected {
                EngineMode::Gaming
            } else if input.has_hardware_keyboard && input.has_pointer {
                EngineMode::Desktop
            } else {
                EngineMode::Gaming
            }
        }
        ClientDeviceClass::MacOsDesktop | ClientDeviceClass::WindowsDesktop => {
            if input.controller_connected && !input.has_hardware_keyboard {
                EngineMode::Gaming
            } else {
                EngineMode::Desktop
            }
        }
    }
}
