//! Analog dead-zone, outer saturation, inversion, and button deduplication (`Phase 5.3`).

use crate::model::{
    ControllerInputEvent, NormalizedButton, NormalizedControllerState, RawControllerInput,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StickCalibration {
    /// Inner radial dead-zone [0.0..0.45]. Default 0.0 avoids double dead-zoning against games.
    pub inner_deadzone: f32,
    /// Outer saturation [0.55..1.0]. Default 1.0 passes full dynamic range.
    pub outer_saturation: f32,
    /// Linear post-deadzone multiplier clamped cleanly [0.2..2.5].
    pub sensitivity: f32,
    pub invert_left_y: bool,
    pub invert_right_y: bool,
    /// Trigger activation floor [0.0..0.5].
    pub trigger_threshold: f32,
}

impl Default for StickCalibration {
    fn default() -> Self {
        Self {
            inner_deadzone: 0.0,
            outer_saturation: 1.0,
            sensitivity: 1.0,
            invert_left_y: false,
            invert_right_y: false,
            trigger_threshold: 0.02,
        }
    }
}

impl StickCalibration {
    pub fn sanitized(&self) -> Self {
        let inner = clamp_finite(self.inner_deadzone, 0.0, 0.45, 0.0);
        let outer = clamp_finite(self.outer_saturation, (inner + 0.1).max(0.55), 1.0, 1.0);
        let sens = clamp_finite(self.sensitivity, 0.2, 2.5, 1.0);
        let trig = clamp_finite(self.trigger_threshold, 0.0, 0.5, 0.02);
        Self {
            inner_deadzone: inner,
            outer_saturation: outer,
            sensitivity: sens,
            invert_left_y: self.invert_left_y,
            invert_right_y: self.invert_right_y,
            trigger_threshold: trig,
        }
    }
}

fn clamp_finite(val: f32, lo: f32, hi: f32, fallback: f32) -> f32 {
    if !val.is_finite() {
        return fallback;
    }
    val.clamp(lo, hi)
}

/// Applies scaled radial dead-zone + outer saturation + optional Y inversion cleanly.
pub fn apply_radial_deadzone(
    raw_x: f32,
    raw_y: f32,
    inner_deadzone: f32,
    outer_saturation: f32,
    sensitivity: f32,
    invert_y: bool,
) -> (f32, f32) {
    let x = clamp_finite(raw_x, -1.0, 1.0, 0.0);
    let mut y = clamp_finite(raw_y, -1.0, 1.0, 0.0);
    if invert_y {
        y = -y;
    }

    let mag = (x * x + y * y).sqrt();
    if mag <= inner_deadzone || mag <= 1e-6 {
        return (0.0, 0.0);
    }

    let span = (outer_saturation - inner_deadzone).max(0.05);
    let scaled_mag = (((mag - inner_deadzone) / span).clamp(0.0, 1.0) * sensitivity).min(1.0);
    let scale = scaled_mag / mag;
    ((x * scale).clamp(-1.0, 1.0), (y * scale).clamp(-1.0, 1.0))
}

pub fn normalize_trigger(raw: f32, threshold: f32) -> f32 {
    let val = clamp_finite(raw, 0.0, 1.0, 0.0);
    if val <= threshold {
        return 0.0;
    }
    let span = (1.0 - threshold).max(0.05);
    ((val - threshold) / span).clamp(0.0, 1.0)
}

/// Normalizes sticks/triggers, remaps buttons per profile, and deduplicates button edge events.
pub fn normalize_controller_input(
    raw: &RawControllerInput,
    button_remap: &BTreeMap<NormalizedButton, NormalizedButton>,
    calibration: &StickCalibration,
    previous_buttons: &BTreeSet<NormalizedButton>,
) -> (NormalizedControllerState, Vec<ControllerInputEvent>) {
    let cal = calibration.sanitized();
    let (lx, ly) = apply_radial_deadzone(
        raw.left_x,
        raw.left_y,
        cal.inner_deadzone,
        cal.outer_saturation,
        cal.sensitivity,
        cal.invert_left_y,
    );
    let (rx, ry) = apply_radial_deadzone(
        raw.right_x,
        raw.right_y,
        cal.inner_deadzone,
        cal.outer_saturation,
        cal.sensitivity,
        cal.invert_right_y,
    );

    let mut mapped_buttons = BTreeSet::new();
    for btn in &raw.raw_buttons {
        let target = button_remap.get(btn).copied().unwrap_or(*btn);
        mapped_buttons.insert(target);
    }

    let mut events = Vec::new();
    for btn in &mapped_buttons {
        if !previous_buttons.contains(btn) {
            events.push(ControllerInputEvent::ButtonDown(*btn));
        }
    }
    for btn in previous_buttons {
        if !mapped_buttons.contains(btn) {
            events.push(ControllerInputEvent::ButtonUp(*btn));
        }
    }

    let state = NormalizedControllerState {
        buttons: mapped_buttons,
        left_x: lx,
        left_y: ly,
        right_x: rx,
        right_y: ry,
        left_trigger: normalize_trigger(raw.left_trigger, cal.trigger_threshold),
        right_trigger: normalize_trigger(raw.right_trigger, cal.trigger_threshold),
    };
    (state, events)
}
