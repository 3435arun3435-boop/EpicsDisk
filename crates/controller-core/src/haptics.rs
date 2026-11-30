//! Capability-gated rumble & trigger haptics with graceful fallback and phone-vibration separation (`Phase 5.5`).

use crate::model::ControllerCapabilities;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum HapticCommand {
    Rumble {
        low_freq: f32,
        high_freq: f32,
    },
    TriggerEffect {
        left: f32,
        right: f32,
    },
    TestPulse {
        low_freq: f32,
        high_freq: f32,
        duration_ms: u16,
    },
    StopAll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HapticsPreferences {
    pub enabled: bool,
    /// Strength percentage [0..100]
    pub strength_pct: u8,
    /// Optional phone vibration fallback is kept strictly separate from controller rumble.
    pub allow_phone_vibration_fallback: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HapticDispatchOutcome {
    HardwareDualRumble { low: f32, high: f32 },
    HardwareTriggerEffect { left: f32, right: f32 },
    FallbackBasicRumble { low: f32, high: f32, reason: String },
    PhoneFallbackOnly { intensity: f32 },
    StoppedAll,
    SuppressedUnavailable(String),
}

fn scale_val(v: f32, strength_pct: u8) -> f32 {
    let clean = if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    };
    (clean * (strength_pct.min(100) as f32 / 100.0)).clamp(0.0, 1.0)
}

/// Evaluates capability-gated haptic output, never faking adaptive triggers or mixing phone buzz with controller rumble.
pub fn dispatch_haptics(
    caps: &ControllerCapabilities,
    cmd: HapticCommand,
    prefs: &HapticsPreferences,
) -> HapticDispatchOutcome {
    if matches!(cmd, HapticCommand::StopAll) || !prefs.enabled || prefs.strength_pct == 0 {
        return HapticDispatchOutcome::StoppedAll;
    }

    match cmd {
        HapticCommand::StopAll => HapticDispatchOutcome::StoppedAll,
        HapticCommand::Rumble {
            low_freq,
            high_freq,
        } => {
            let low = scale_val(low_freq, prefs.strength_pct);
            let high = scale_val(high_freq, prefs.strength_pct);
            if caps.dual_rumble {
                HapticDispatchOutcome::HardwareDualRumble { low, high }
            } else if prefs.allow_phone_vibration_fallback {
                HapticDispatchOutcome::PhoneFallbackOnly {
                    intensity: low.max(high),
                }
            } else {
                HapticDispatchOutcome::SuppressedUnavailable(
                    "Controller lacks dual-motor rumble capability.".to_string(),
                )
            }
        }
        HapticCommand::TriggerEffect { left, right } => {
            let l = scale_val(left, prefs.strength_pct);
            let r = scale_val(right, prefs.strength_pct);
            if caps.trigger_rumble {
                HapticDispatchOutcome::HardwareTriggerEffect { left: l, right: r }
            } else if caps.dual_rumble {
                HapticDispatchOutcome::FallbackBasicRumble {
                    low: l.max(r) * 0.65,
                    high: l.max(r) * 0.45,
                    reason:
                        "Controller lacks trigger actuators; fell back cleanly to basic rumble."
                            .to_string(),
                }
            } else {
                HapticDispatchOutcome::SuppressedUnavailable(
                    "Trigger haptics unsupported on controller.".to_string(),
                )
            }
        }
        HapticCommand::TestPulse {
            low_freq,
            high_freq,
            duration_ms,
        } => {
            if !caps.dual_rumble {
                return HapticDispatchOutcome::SuppressedUnavailable(
                    "Test pulse disallowed: physical controller rumble capability not detected."
                        .to_string(),
                );
            }
            let _bounded_ms = duration_ms.min(500);
            HapticDispatchOutcome::HardwareDualRumble {
                low: scale_val(low_freq, prefs.strength_pct),
                high: scale_val(high_freq, prefs.strength_pct),
            }
        }
    }
}
