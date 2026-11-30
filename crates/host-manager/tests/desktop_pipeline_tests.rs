//! Automated unit tests for Tasks B & C (Desktop Audio Playback States + Desktop HDR Cache & Format Handling).

use nexadesk_host_manager::desktop_audio::{
    evaluate_desktop_audio_state, DesktopAudioPlaybackProbe, DesktopAudioPlaybackState,
};
use nexadesk_host_manager::desktop_hdr::{
    requires_surface_recreate, DxgiColorSpace, DxgiPixelFormat, SurfaceCacheKey,
};

#[test]
fn task_b_desktop_audio_state_classifies_unavailable_missing_muted_interrupted_and_ready() {
    // 1. Interrupted / device invalidated (headphone/device switch)
    let interrupted = evaluate_desktop_audio_state(&DesktopAudioPlaybackProbe {
        detected_endpoints: vec!["Speakers (Realtek)".to_string()],
        wasapi_device_invalidated: true,
        webrtc_audio_transceiver_active: true,
        dom_video_muted: false,
        user_gesture_unmuted: true,
    });
    assert_eq!(
        interrupted.state,
        DesktopAudioPlaybackState::InterruptedDeviceInvalidated
    );
    assert!(!interrupted.audible_playback_possible);

    // 2. Zero endpoints on headless host
    let no_ep = evaluate_desktop_audio_state(&DesktopAudioPlaybackProbe {
        detected_endpoints: Vec::new(),
        wasapi_device_invalidated: false,
        webrtc_audio_transceiver_active: true,
        dom_video_muted: false,
        user_gesture_unmuted: true,
    });
    assert_eq!(no_ep.state, DesktopAudioPlaybackState::EndpointUnavailable);

    // 3. Upstream nexa-web video-only transceiver missing Audio
    let missing_rtc = evaluate_desktop_audio_state(&DesktopAudioPlaybackProbe {
        detected_endpoints: vec!["CABLE Input (VB-Audio Virtual Cable)".to_string()],
        wasapi_device_invalidated: false,
        webrtc_audio_transceiver_active: false,
        dom_video_muted: true,
        user_gesture_unmuted: false,
    });
    assert_eq!(
        missing_rtc.state,
        DesktopAudioPlaybackState::WebRtcAudioTrackMissing
    );

    // 4. WebRTC audio present, but <video muted> or autoplay awaits gesture
    let muted = evaluate_desktop_audio_state(&DesktopAudioPlaybackProbe {
        detected_endpoints: vec!["CABLE Input (VB-Audio Virtual Cable)".to_string()],
        wasapi_device_invalidated: false,
        webrtc_audio_transceiver_active: true,
        dom_video_muted: true,
        user_gesture_unmuted: false,
    });
    assert_eq!(
        muted.state,
        DesktopAudioPlaybackState::MutedAwaitingUserGesture
    );

    // 5. All software prerequisites satisfied (physical playback still unverified!)
    let ready = evaluate_desktop_audio_state(&DesktopAudioPlaybackProbe {
        detected_endpoints: vec!["CABLE Input (VB-Audio Virtual Cable)".to_string()],
        wasapi_device_invalidated: false,
        webrtc_audio_transceiver_active: true,
        dom_video_muted: false,
        user_gesture_unmuted: true,
    });
    assert_eq!(ready.state, DesktopAudioPlaybackState::Ready);
    assert!(ready.audible_playback_possible);
    assert!(!ready.physical_playback_verified);
}

#[test]
fn task_c_surface_cache_invalidates_on_hdr_toggle_at_identical_resolution() {
    let sdr = SurfaceCacheKey {
        width: 1920,
        height: 1080,
        format: DxgiPixelFormat::B8G8R8A8Unorm,
        color_space: DxgiColorSpace::RgbFullG22NoneP709,
    };
    let hdr_scrgb = SurfaceCacheKey {
        width: 1920,
        height: 1080,
        format: DxgiPixelFormat::R16G16B16A16Float,
        color_space: DxgiColorSpace::RgbFullG10NoneP709,
    };
    let hdr_pq = SurfaceCacheKey {
        width: 1920,
        height: 1080,
        format: DxgiPixelFormat::R16G16B16A16Float,
        color_space: DxgiColorSpace::RgbFullG2084NoneP2020,
    };

    assert!(requires_surface_recreate(None, &sdr));
    assert!(!requires_surface_recreate(Some(&sdr), &sdr));
    // Toggling HDR ON at same 1920x1080 resolution MUST force texture recreation!
    assert!(requires_surface_recreate(Some(&sdr), &hdr_scrgb));
    // Color-space switch (scRGB -> PQ) at same format/resolution MUST also recreate!
    assert!(requires_surface_recreate(Some(&hdr_scrgb), &hdr_pq));
}
