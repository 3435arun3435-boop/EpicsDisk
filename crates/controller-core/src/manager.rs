//! Stateful multi-controller manager handling hot-plug, slot assignment, profile matching,
//! authenticated session ownership, and anti-stuck disconnect teardown (`Phase 5.2 / 5.7`).

use crate::haptics::{dispatch_haptics, HapticCommand, HapticDispatchOutcome, HapticsPreferences};
use crate::model::{
    ControllerDescriptor, ControllerInputEvent, NormalizedControllerState, RawControllerInput,
};
use crate::normalization::normalize_controller_input;
use crate::profiles::{ControllerMappingProfile, ProfileError};
use nexadesk_client_core::ClientSessionStateMachine;
use nexadesk_host_manager::SessionPermissions;
use std::collections::BTreeMap;

pub const MAX_CONTROLLER_SLOTS: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControllerCapacityError {
    SlotsFull,
}

#[derive(Debug, Clone)]
pub struct ManagedControllerSlot {
    pub slot_index: u8,
    pub descriptor: ControllerDescriptor,
    pub profile: ControllerMappingProfile,
    pub state: NormalizedControllerState,
}

#[derive(Debug, Default)]
pub struct ControllerManager {
    slots: BTreeMap<String, ManagedControllerSlot>,
}

impl ControllerManager {
    pub fn connected_count(&self) -> usize {
        self.slots.len()
    }

    pub fn get(&self, session_scoped_id: &str) -> Option<&ManagedControllerSlot> {
        self.slots.get(session_scoped_id)
    }

    /// Connects a controller returning an explicit error when all 8 slots are occupied.
    pub fn try_on_connected(
        &mut self,
        desc: ControllerDescriptor,
    ) -> Result<u8, ControllerCapacityError> {
        if let Some(existing) = self.slots.get(&desc.session_scoped_id) {
            return Ok(existing.slot_index);
        }
        let used_indices: Vec<u8> = self.slots.values().map(|s| s.slot_index).collect();
        let next_slot = (0u8..MAX_CONTROLLER_SLOTS as u8)
            .find(|i| !used_indices.contains(i))
            .ok_or(ControllerCapacityError::SlotsFull)?;
        let profile = ControllerMappingProfile::default_for_descriptor(&desc);
        self.slots.insert(
            desc.session_scoped_id.clone(),
            ManagedControllerSlot {
                slot_index: next_slot,
                descriptor: desc,
                profile,
                state: NormalizedControllerState::neutral(),
            },
        );
        Ok(next_slot)
    }

    pub fn on_connected(&mut self, desc: ControllerDescriptor) -> u8 {
        self.try_on_connected(desc).unwrap_or(u8::MAX)
    }

    /// Removes controller on unplug/BT drop and returns neutral state + StopAll haptic signal.
    pub fn on_disconnected(
        &mut self,
        session_scoped_id: &str,
    ) -> Option<(u8, NormalizedControllerState, HapticCommand)> {
        self.slots.remove(session_scoped_id).map(|slot| {
            (
                slot.slot_index,
                NormalizedControllerState::neutral(),
                HapticCommand::StopAll,
            )
        })
    }

    pub fn apply_profile(
        &mut self,
        session_scoped_id: &str,
        profile: ControllerMappingProfile,
    ) -> Result<(), ProfileError> {
        profile.validate()?;
        let slot = self
            .slots
            .get_mut(session_scoped_id)
            .ok_or(ProfileError::DeviceMismatch)?;
        if !profile.matches_descriptor(&slot.descriptor) {
            return Err(ProfileError::DeviceMismatch);
        }
        slot.profile = profile;
        Ok(())
    }

    /// Processes input strictly when the Phase 4 session is streaming-authorized and `perms.input == true`.
    pub fn process_input(
        &mut self,
        session_scoped_id: &str,
        raw: &RawControllerInput,
        session: &ClientSessionStateMachine,
        perms: &SessionPermissions,
    ) -> Result<(u8, NormalizedControllerState, Vec<ControllerInputEvent>), String> {
        if !session.is_streaming_input_authorized() || !perms.input {
            return Err(
                "Input rejected: session unauthenticated/inactive or View-Only input=false"
                    .to_string(),
            );
        }
        let slot = self
            .slots
            .get_mut(session_scoped_id)
            .ok_or_else(|| format!("Unknown controller id: {session_scoped_id}"))?;
        let (next_state, events) = normalize_controller_input(
            raw,
            &slot.profile.button_remap,
            &slot.profile.calibration,
            &slot.state.buttons,
        );
        slot.state = next_state.clone();
        Ok((slot.slot_index, next_state, events))
    }

    pub fn evaluate_haptics(
        &self,
        session_scoped_id: &str,
        cmd: HapticCommand,
        prefs: &HapticsPreferences,
    ) -> Result<HapticDispatchOutcome, String> {
        let slot = self
            .slots
            .get(session_scoped_id)
            .ok_or_else(|| format!("Unknown controller id: {session_scoped_id}"))?;
        Ok(dispatch_haptics(&slot.descriptor.capabilities, cmd, prefs))
    }

    /// Emits neutral all-zero states and StopAll across every slot on session end / backgrounding.
    pub fn teardown_all_active_inputs(
        &mut self,
    ) -> Vec<(u8, NormalizedControllerState, HapticCommand)> {
        let mut out = Vec::with_capacity(self.slots.len());
        for slot in self.slots.values_mut() {
            slot.state = NormalizedControllerState::neutral();
            out.push((
                slot.slot_index,
                NormalizedControllerState::neutral(),
                HapticCommand::StopAll,
            ));
        }
        out
    }
}
