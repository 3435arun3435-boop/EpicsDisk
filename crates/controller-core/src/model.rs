//! Normalized controller descriptors, origin isolation, and input/output types (`Phase 5.1`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Strictly prevents conflating Android/macOS client controllers with Windows PC-direct USB/BT devices.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputOrigin {
    ClientDevice { client_device_id: String },
    HostDirect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControllerProfileKind {
    XInput,
    Xbox,
    DualShock4,
    DualSense,
    GenericHid,
    AndroidGamepad,
    MacOsGameController,
    VirtualTouch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportKind {
    Usb,
    Bluetooth,
    UsbOtg,
    BuiltIn,
    Virtual,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RumbleSupportLevel {
    None,
    Basic,
    DualMotor,
    TriggerHaptics,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ControllerCapabilities {
    pub dual_rumble: bool,
    pub trigger_rumble: bool,
    pub analog_triggers: bool,
    pub gyro: bool,
    pub battery_reporting: bool,
}

impl ControllerCapabilities {
    pub fn rumble_level(&self) -> RumbleSupportLevel {
        if self.trigger_rumble {
            RumbleSupportLevel::TriggerHaptics
        } else if self.dual_rumble {
            RumbleSupportLevel::DualMotor
        } else {
            RumbleSupportLevel::None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControllerDescriptor {
    pub session_scoped_id: String,
    pub display_name: String,
    pub origin: InputOrigin,
    pub vendor_id: Option<u16>,
    pub product_id: Option<u16>,
    pub transport: TransportKind,
    pub profile_kind: ControllerProfileKind,
    pub capabilities: ControllerCapabilities,
    pub battery_pct: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NormalizedButton {
    South,
    East,
    West,
    North,
    LeftBumper,
    RightBumper,
    BackOrShare,
    StartOrOptions,
    Guide,
    LeftStickClick,
    RightStickClick,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawControllerInput {
    pub raw_buttons: BTreeSet<NormalizedButton>,
    pub left_x: f32,
    pub left_y: f32,
    pub right_x: f32,
    pub right_y: f32,
    pub left_trigger: f32,
    pub right_trigger: f32,
}

impl Default for RawControllerInput {
    fn default() -> Self {
        Self {
            raw_buttons: BTreeSet::new(),
            left_x: 0.0,
            left_y: 0.0,
            right_x: 0.0,
            right_y: 0.0,
            left_trigger: 0.0,
            right_trigger: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct NormalizedControllerState {
    pub buttons: BTreeSet<NormalizedButton>,
    pub left_x: f32,
    pub left_y: f32,
    pub right_x: f32,
    pub right_y: f32,
    pub left_trigger: f32,
    pub right_trigger: f32,
}

impl NormalizedControllerState {
    pub fn neutral() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControllerInputEvent {
    ButtonDown(NormalizedButton),
    ButtonUp(NormalizedButton),
}
