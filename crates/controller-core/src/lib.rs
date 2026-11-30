//! NexaDesk Phase 5 shared normalized controller ecosystem library (`nexadesk-controller-core`).

pub mod haptics;
pub mod manager;
pub mod model;
pub mod normalization;
pub mod profiles;

pub use haptics::{dispatch_haptics, HapticCommand, HapticDispatchOutcome, HapticsPreferences};
pub use manager::{ControllerManager, ManagedControllerSlot};
pub use model::{
    ControllerCapabilities, ControllerDescriptor, ControllerInputEvent, ControllerProfileKind,
    InputOrigin, NormalizedButton, NormalizedControllerState, RawControllerInput,
    RumbleSupportLevel, TransportKind,
};
pub use normalization::{
    apply_radial_deadzone, normalize_controller_input, normalize_trigger, StickCalibration,
};
pub use profiles::{
    migrate_profile_from_json, ControllerMappingProfile, ControllerProfileV1, ProfileError,
    CURRENT_PROFILE_SCHEMA_VERSION,
};
