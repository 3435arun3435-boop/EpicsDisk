//! Cross-platform Rust core shell for `apps/macos/`.
//! Contains ZERO Windows-only API imports; native Apple ScreenCaptureKit / Accessibility /
//! GameController bindings live in `platform/macos/NexaDeskMacBridge.swift` under `macOS` builds.

use nexadesk_client_core::{
    resolve_client_mode, AuthenticatedHostClient, ClientDeviceClass, ClientSessionStateMachine,
    CredentialStore, HostTransport, ModeSelectionInput, PreferredModeStore, SessionEvent,
};
use nexadesk_controller_core::{
    ControllerCapacityError, ControllerDescriptor, ControllerManager, ControllerProfileKind,
    ControllerProfileStore, InputOrigin, TransportKind,
};
use nexadesk_host_manager::{EngineMode, HostError};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacOsHostRuntimeReport {
    pub running_on_macos: bool,
    pub apple_hardware_verified: bool,
    pub notes: Vec<String>,
}

pub fn probe_macos_runtime_honesty() -> MacOsHostRuntimeReport {
    #[cfg(target_os = "macos")]
    {
        MacOsHostRuntimeReport {
            running_on_macos: true,
            apple_hardware_verified: false,
            notes: vec![
                "macOS binary compiled; ScreenCaptureKit/Accessibility/GameController still require physical Mac runtime check."
                    .to_string(),
            ],
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        MacOsHostRuntimeReport {
            running_on_macos: false,
            apple_hardware_verified: false,
            notes: vec![
                "BLOCKED: Not running on Apple macOS hardware; shared client-core & controller-core protocol tests executed only."
                    .to_string(),
            ],
        }
    }
}

pub struct MacOsClientCoordinator<T: HostTransport> {
    pub session: ClientSessionStateMachine,
    pub credentials: CredentialStore,
    pub preferences: PreferredModeStore,
    pub profiles: ControllerProfileStore,
    pub controllers: ControllerManager,
    pub host_client: AuthenticatedHostClient<T>,
}

impl<T: HostTransport> MacOsClientCoordinator<T> {
    pub fn new(transport: T) -> Self {
        Self {
            session: ClientSessionStateMachine::default(),
            credentials: CredentialStore::default(),
            preferences: PreferredModeStore::default(),
            profiles: ControllerProfileStore::default(),
            controllers: ControllerManager::default(),
            host_client: AuthenticatedHostClient::new(transport),
        }
    }

    pub fn effective_mode(
        &self,
        device_id: &str,
        manual_override: Option<EngineMode>,
    ) -> EngineMode {
        resolve_client_mode(
            &ModeSelectionInput {
                device_id: device_id.to_string(),
                device_class: ClientDeviceClass::MacOsDesktop,
                has_touch: false,
                has_hardware_keyboard: true,
                has_pointer: true,
                controller_connected: self.controllers.connected_count() > 0,
                active_session_mode: self.session.active_mode,
                user_manual_override: manual_override,
            },
            &self.preferences,
        )
    }

    pub fn register_macos_controller(
        &mut self,
        id: &str,
        name: &str,
        transport: TransportKind,
        client_id: &str,
    ) -> u8 {
        self.controllers
            .on_connected(Self::macos_descriptor(id, name, transport, client_id))
    }

    /// Attempts to register a macOS controller strictly enforcing the 8-slot hardware cap.
    pub fn try_register_macos_controller(
        &mut self,
        id: &str,
        name: &str,
        transport: TransportKind,
        client_id: &str,
    ) -> Result<u8, ControllerCapacityError> {
        self.controllers
            .try_on_connected(Self::macos_descriptor(id, name, transport, client_id))
    }

    fn macos_descriptor(
        id: &str,
        name: &str,
        transport: TransportKind,
        client_id: &str,
    ) -> ControllerDescriptor {
        ControllerDescriptor {
            session_scoped_id: id.to_string(),
            display_name: name.to_string(),
            origin: InputOrigin::ClientDevice {
                client_device_id: client_id.to_string(),
            },
            vendor_id: None,
            product_id: None,
            transport,
            profile_kind: ControllerProfileKind::MacOsGameController,
            capabilities: Default::default(),
            battery_pct: None,
        }
    }

    /// Atomically persists paired host credentials, mode preferences, and controller profiles.
    pub fn save_state_to_dir(&self, dir: &Path) -> Result<(), HostError> {
        self.credentials
            .save_to_file(&dir.join("credentials.json"))?;
        self.preferences
            .save_to_file(&dir.join("preferred_modes.json"))?;
        self.profiles
            .save_to_file(&dir.join("controller_profiles.json"))
    }

    /// Restores paired host credentials, mode preferences, and controller profiles from disk.
    pub fn load_state_from_dir(&mut self, dir: &Path) -> Vec<String> {
        let mut warnings = Vec::new();
        let (creds, w1) = CredentialStore::load_from_file(&dir.join("credentials.json"));
        self.credentials = creds;
        if let Some(w) = w1 {
            warnings.push(w);
        }

        let (prefs, w2) = PreferredModeStore::load_from_file(&dir.join("preferred_modes.json"));
        self.preferences = prefs;
        if let Some(w) = w2 {
            warnings.push(w);
        }

        let (profiles, w3) =
            ControllerProfileStore::load_from_file(&dir.join("controller_profiles.json"));
        self.profiles = profiles;
        if let Some(w) = w3 {
            warnings.push(w);
        }
        warnings
    }

    pub fn disconnect_cleanly(&mut self) {
        let _ = self.controllers.teardown_all_active_inputs();
        let _ = self.session.apply(SessionEvent::Disconnect);
    }
}
