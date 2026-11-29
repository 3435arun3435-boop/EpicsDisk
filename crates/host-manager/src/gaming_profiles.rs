//! Adaptive gaming profile recommender tailored for GTX 1650 (4 GB VRAM),
//! i7-4790S, 16 GB DDR3, and real measured LAN/VPN capacity.

use crate::telemetry::{HostTelemetrySample, NetworkProbeSample, SunshineStreamDiagnostics};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GamingQualityPreset {
    Quality,
    #[default]
    Balanced,
    SmoothGameplay,
    LowLatency,
}

/// Hardware + network grounded recommendation (read-only advice; never mutates `sunshine.conf` silently).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveProfileRecommendation {
    pub preset: GamingQualityPreset,
    pub resolution: String,
    pub stream_fps_target: u32,
    pub expected_game_fps_note: String,
    pub bitrate_kbps: u32,
    pub codec: String,
    pub frame_pacing: String,
    pub audio_fx_on: bool,
    pub hdr_enabled: bool,
    pub sunshine_conf_mutated: bool,
    pub requires_user_approval: bool,
    pub warnings: Vec<String>,
    pub rationale: String,
}

/// Computes an honest, telemetry-backed recommendation without assuming 1440p fits every game or network.
pub fn recommend_gaming_profile(
    requested: GamingQualityPreset,
    host: &HostTelemetrySample,
    net: Option<&NetworkProbeSample>,
    is_wifi_24ghz: bool,
    client_hdr_supported: bool,
) -> AdaptiveProfileRecommendation {
    recommend_gaming_profile_with_diagnostics(
        requested,
        host,
        net,
        is_wifi_24ghz,
        client_hdr_supported,
        None,
    )
}

/// Recommendation variant incorporating Sunshine runtime session & encoder timeout diagnostics.
pub fn recommend_gaming_profile_with_diagnostics(
    requested: GamingQualityPreset,
    host: &HostTelemetrySample,
    net: Option<&NetworkProbeSample>,
    is_wifi_24ghz: bool,
    client_hdr_supported: bool,
    sunshine_diag: Option<&SunshineStreamDiagnostics>,
) -> AdaptiveProfileRecommendation {
    let mut warnings = Vec::new();
    let vram_high = host.vram_pressure_pct.is_some_and(|p| p >= 85.0);
    let net_bad = net.is_some_and(|n| {
        n.jitter_ms.unwrap_or(0.0) >= 20.0
            || n.packet_loss_pct.unwrap_or(0.0) >= 1.5
            || n.p95_rtt_ms.unwrap_or(0.0) >= 80.0
    });
    let dual_sessions = sunshine_diag.is_some_and(|d| d.max_concurrent_sessions > 1);
    let nvenc_stalled = sunshine_diag.is_some_and(|d| {
        d.nvenc_encode_timeout_count > 0
            || d.wsasend_enobufs_count > 0
            || d.hdr_capture_format_detected
    });

    if vram_high {
        warnings.push(
            "High VRAM utilization on GTX 1650 (4 GB): lower in-game textures/resolution before expecting stable 40-60 FPS.".to_string(),
        );
    }
    if net_bad {
        warnings.push(
            "Elevated network jitter/loss detected: bitrate automatically capped conservatively to prevent frame drops.".to_string(),
        );
    }
    if is_wifi_24ghz {
        warnings.push(
            "2.4 GHz Wi-Fi detected: keep Audio FX = ON in Moonlight and avoid aggressive high bitrates."
                .to_string(),
        );
    }
    if dual_sessions {
        warnings.push(
            "Multiple concurrent Sunshine sessions detected: dual NVENC encoders + shared 72.2 Mbps 2.4 GHz Wi-Fi cause frame timeouts and WSAENOBUFS 10055 drops; stream to 1 Moonlight client at a time."
                .to_string(),
        );
    }
    if nvenc_stalled {
        warnings.push(
            "Observed NVENC timeout or Auto-HDR FP16 capture transition: disable Windows Auto HDR during GTX 1650 streaming if encoder stalls recur (requires owner approval)."
                .to_string(),
        );
    }

    match requested {
        GamingQualityPreset::Quality => {
            let can_2k = !vram_high && !net_bad && !is_wifi_24ghz && !dual_sessions;
            let (res, bitrate, fps, note) = if can_2k {
                (
                    "2560x1440".to_string(),
                    16_000,
                    60,
                    "Target 40-50+ actual gameplay FPS if GTX 1650 4 GB VRAM is not oversubscribed; if game drops below 40 FPS, fall back to 1080p."
                        .to_string(),
                )
            } else {
                warnings.push(
                    "Downgraded 1440p Quality recommendation to sustainable 1080p due to 2.4 GHz Wi-Fi, jitter, or 4 GB VRAM pressure."
                        .to_string(),
                );
                (
                    "1920x1080".to_string(),
                    if net_bad { 8_000 } else { 10_000 },
                    60,
                    "1080p keeps GTX 1650 4 GB VRAM & 2.4 GHz link stable.".to_string(),
                )
            };
            AdaptiveProfileRecommendation {
                preset: requested,
                resolution: res,
                stream_fps_target: fps,
                expected_game_fps_note: note,
                bitrate_kbps: bitrate,
                codec: "hevc_nvenc".to_string(),
                frame_pacing: "balanced".to_string(),
                audio_fx_on: true,
                hdr_enabled: client_hdr_supported && can_2k,
                sunshine_conf_mutated: false,
                requires_user_approval: true,
                warnings,
                rationale: "Evaluated 1440p Quality target strictly against GTX 1650 VRAM headroom and network stability.".to_string(),
            }
        }
        GamingQualityPreset::Balanced => AdaptiveProfileRecommendation {
            preset: requested,
            resolution: "1920x1080".to_string(),
            stream_fps_target: 60,
            expected_game_fps_note: "Targets steady 60 Hz pacing on 1080p; reduce in-game graphics if GTX 1650 falls below 50 FPS.".to_string(),
            bitrate_kbps: if dual_sessions {
                6_000
            } else if net_bad || is_wifi_24ghz {
                8_500
            } else {
                14_000
            },
            codec: "hevc_nvenc".to_string(),
            frame_pacing: "balanced".to_string(),
            audio_fx_on: true,
            hdr_enabled: false,
            sunshine_conf_mutated: false,
            requires_user_approval: true,
            warnings,
            rationale: "Balanced Phase 2/3 proven Wi-Fi baseline preserving frame pacing and Audio FX ON stability.".to_string(),
        },
        GamingQualityPreset::SmoothGameplay => AdaptiveProfileRecommendation {
            preset: requested,
            resolution: if vram_high {
                "1280x720".to_string()
            } else {
                "1920x1080".to_string()
            },
            stream_fps_target: 60,
            expected_game_fps_note: "Prioritizes consistent frame pacing and zero stutter over peak pixel count.".to_string(),
            bitrate_kbps: if net_bad { 6_500 } else { 8_000 },
            codec: "hevc_nvenc".to_string(),
            frame_pacing: "balanced".to_string(),
            audio_fx_on: true,
            hdr_enabled: false,
            sunshine_conf_mutated: false,
            requires_user_approval: true,
            warnings,
            rationale: "Smooth Gameplay trims excess bitrate and avoids HDR overhead to stabilize long 30+ minute sessions.".to_string(),
        },
        GamingQualityPreset::LowLatency => AdaptiveProfileRecommendation {
            preset: requested,
            resolution: "1920x1080".to_string(),
            stream_fps_target: 60,
            expected_game_fps_note: "Minimizes encode/decode buffer queue while keeping conservative bitrate headroom.".to_string(),
            bitrate_kbps: if net_bad { 7_000 } else { 8_500 },
            codec: "hevc_nvenc".to_string(),
            frame_pacing: "lowest_latency".to_string(),
            audio_fx_on: true,
            hdr_enabled: false,
            sunshine_conf_mutated: false,
            requires_user_approval: true,
            warnings,
            rationale: "Low Latency prioritizes hardware NVENC + minimal client queueing without bitrate saturation.".to_string(),
        },
    }
}
