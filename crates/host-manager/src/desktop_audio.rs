//! Phase 3 Milestone 4A — Desktop Audio Pipeline Diagnostic Model (Track C).
//!
//! Provides read-only audit helpers describing why `dollarkillerx/NexaDesk` lacked audio in the
//! Chrome browser viewer (`nexa-web` + `nexa-web-page`) while exposing WASAPI loopback only to native
//! `nexa-session` clients.
//!
//! Never modifies Windows default audio endpoints, volume, or mixer state.

use serde::{Deserialize, Serialize};

/// Classification of a detected Windows audio render/capture endpoint name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioEndpointKind {
    PhysicalRender,
    VbCableVirtual,
    Other,
}

/// Transport-level Desktop audio readiness status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DesktopAudioTransportStatus {
    /// Upstream `WasapiLoopback` + Opus exists for native client sessions when endpoints are present.
    NativeLoopbackReady,
    /// No active audio render endpoints detected for WASAPI loopback.
    NoActiveRenderEndpoint,
    /// Upstream browser viewer stack (`nexa-web`, `nexa-web-page`, `agent/web.rs`) lacks audio pipeline.
    BrowserWebRtcUnimplemented,
}

/// Full read-only audit of Desktop Mode audio readiness on Windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesktopAudioAuditReport {
    pub detected_endpoints: Vec<String>,
    pub vb_cable_present: bool,
    pub physical_render_present: bool,
    pub native_wasapi_status: DesktopAudioTransportStatus,
    pub browser_viewer_status: DesktopAudioTransportStatus,
    pub physical_audio_playback_verified: bool,
    pub browser_blockers: Vec<String>,
    pub recommendations: Vec<String>,
}

/// Classifies an endpoint string non-destructively.
pub fn classify_audio_endpoint(name: &str) -> AudioEndpointKind {
    let lower = name.to_ascii_lowercase();
    if lower.contains("cable") || lower.contains("vb-audio") {
        AudioEndpointKind::VbCableVirtual
    } else if !lower.trim().is_empty() {
        AudioEndpointKind::PhysicalRender
    } else {
        AudioEndpointKind::Other
    }
}

/// Produces a deterministic read-only audit from discovered Windows audio endpoint names.
pub fn audit_desktop_audio_pipeline(endpoints: &[String]) -> DesktopAudioAuditReport {
    let mut vb_cable_present = false;
    let mut physical_render_present = false;

    for ep in endpoints {
        match classify_audio_endpoint(ep) {
            AudioEndpointKind::VbCableVirtual => vb_cable_present = true,
            AudioEndpointKind::PhysicalRender => physical_render_present = true,
            AudioEndpointKind::Other => {}
        }
    }

    let native_wasapi_status = if vb_cable_present || physical_render_present {
        DesktopAudioTransportStatus::NativeLoopbackReady
    } else {
        DesktopAudioTransportStatus::NoActiveRenderEndpoint
    };

    let mut recommendations = vec![
        "Use Gaming Mode (Sunshine + Moonlight) for verified 48 kHz Opus audio today.".to_string(),
        "Keep Windows default audio endpoints and volumes unchanged until browser WebRTC audio track support is implemented."
            .to_string(),
    ];
    if vb_cable_present && !physical_render_present {
        recommendations.push(
            "Only VB-CABLE virtual sink detected; verify host applications route sound to the active default eConsole render endpoint during future native tests."
                .to_string(),
        );
    }

    DesktopAudioAuditReport {
        detected_endpoints: endpoints.to_vec(),
        vb_cable_present,
        physical_render_present,
        native_wasapi_status,
        browser_viewer_status: DesktopAudioTransportStatus::BrowserWebRtcUnimplemented,
        physical_audio_playback_verified: false,
        browser_blockers: vec![
            "nexa-agent/src/web.rs hardcodes perms.audio = false and provides no audio methods on WebHost.".to_string(),
            "nexa-web/src/rtc.rs handles only Event::MediaAdded(MediaKind::Video); no Opus audio track exists in str0m SDP/media loop.".to_string(),
            "nexa-web-page/web/app.js creates only addTransceiver(\"video\", { direction: \"recvonly\" }).".to_string(),
            "nexa-web-page/web/index.html hardcodes <video id=\"screen\" autoplay playsinline muted>.".to_string(),
        ],
        recommendations,
    }
}
