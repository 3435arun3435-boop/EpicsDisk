//! Stutter root-cause classification engine with confidence scoring and JSON/CSV export.
//! Never guesses a network cause when telemetry shows GPU, VRAM, NVENC, or client bottlenecks.

use crate::telemetry::{
    ClientOverlayMetrics, HostTelemetrySample, NetworkProbeSample, SunshineStreamDiagnostics,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// All 14 root-cause classifications defined by NexaDesk Gaming Stability spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StutterCause {
    GameRenderingBottleneck,
    CpuBottleneck,
    GpuBottleneck,
    VramPressure,
    NvencEncodingBottleneck,
    NetworkPacketLoss,
    NetworkJitter,
    NetworkCongestion,
    ClientDecoderBottleneck,
    ClientRenderBottleneck,
    AudioBufferUnderrun,
    ControllerDisconnect,
    ThermalOrPowerThrottling,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConfidenceLevel {
    High,
    Medium,
    Low,
    InsufficientData,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StutterEvent {
    pub timestamp_epoch_ms: u64,
    pub cause: StutterCause,
    pub confidence: ConfidenceLevel,
    pub observed_metric: String,
    pub recommended_correction: String,
    pub correction_applied: bool,
    pub before_after: Option<String>,
}

/// Evaluates real host, network, and optional client telemetry to classify bottlenecks accurately.
pub fn classify_stutter_events(
    host: &HostTelemetrySample,
    net: Option<&NetworkProbeSample>,
    client: Option<&ClientOverlayMetrics>,
) -> Vec<StutterEvent> {
    classify_session_stutter_events(host, net, client, None)
}

/// Evaluates host telemetry, network metrics, optional Moonlight overlay metrics, and read-only
/// Sunshine runtime diagnostics (e.g. `NvEnc encode wait timeout`, `WSASendMsg 10055`, concurrent sessions).
pub fn classify_session_stutter_events(
    host: &HostTelemetrySample,
    net: Option<&NetworkProbeSample>,
    client: Option<&ClientOverlayMetrics>,
    sunshine_diag: Option<&SunshineStreamDiagnostics>,
) -> Vec<StutterEvent> {
    let mut events = Vec::new();
    let ts = host.timestamp_epoch_ms;

    // 1. Hardware Thermal / VRAM / GPU / NVENC / CPU bottlenecks
    if let Some(temp) = host.gpu_temp_c {
        if temp >= 84.0 {
            events.push(StutterEvent {
                timestamp_epoch_ms: ts,
                cause: StutterCause::ThermalOrPowerThrottling,
                confidence: ConfidenceLevel::High,
                observed_metric: format!("gpu_temp_c={temp:.1}C"),
                recommended_correction:
                    "Improve PC chassis airflow or reduce in-game GPU load/FPS cap.".to_string(),
                correction_applied: false,
                before_after: None,
            });
        }
    }

    if let Some(vram_pct) = host.vram_pressure_pct {
        if vram_pct >= 88.0 {
            events.push(StutterEvent {
                timestamp_epoch_ms: ts,
                cause: StutterCause::VramPressure,
                confidence: ConfidenceLevel::High,
                observed_metric: format!(
                    "vram_pressure={vram_pct:.1}% ({:?}/{:?} MB)",
                    host.vram_used_mb, host.vram_total_mb
                ),
                recommended_correction:
                    "Lower game texture quality/resolution (e.g. 1080p) and close GPU-heavy browser tabs to stay inside 4 GB GTX 1650 VRAM."
                        .to_string(),
                correction_applied: false,
                before_after: None,
            });
        }
    }

    if let Some(enc) = host.nvenc_encoder_util_pct {
        if enc >= 85 {
            events.push(StutterEvent {
                timestamp_epoch_ms: ts,
                cause: StutterCause::NvencEncodingBottleneck,
                confidence: ConfidenceLevel::High,
                observed_metric: format!("nvenc_encoder_util_pct={enc}%"),
                recommended_correction:
                    "Reduce stream encode resolution/FPS or switch to faster NVENC preset without exceeding VRAM."
                        .to_string(),
                correction_applied: false,
                before_after: None,
            });
        }
    }

    if let Some(cpu) = host.cpu_total_pct {
        if cpu >= 90.0 {
            events.push(StutterEvent {
                timestamp_epoch_ms: ts,
                cause: StutterCause::CpuBottleneck,
                confidence: ConfidenceLevel::Medium,
                observed_metric: format!("cpu_total_pct={cpu:.1}%"),
                recommended_correction:
                    "Identify and pause unnecessary high-CPU background apps competing with game & Sunshine."
                        .to_string(),
                correction_applied: false,
                before_after: None,
            });
        }
    }

    if let Some(gpu_util) = host.gpu_util_pct {
        if gpu_util >= 97 {
            let game_low = host.game_rendered_fps.is_some_and(|fps| fps < 45.0);
            events.push(StutterEvent {
                timestamp_epoch_ms: ts,
                cause: if game_low {
                    StutterCause::GameRenderingBottleneck
                } else {
                    StutterCause::GpuBottleneck
                },
                confidence: if game_low {
                    ConfidenceLevel::High
                } else {
                    ConfidenceLevel::Medium
                },
                observed_metric: format!(
                    "gpu_util_pct={gpu_util}%, game_rendered_fps={:?}",
                    host.game_rendered_fps
                ),
                recommended_correction:
                    "Leave ~10% GPU headroom (FSR/lower shadows/cap game FPS slightly) so NVENC capture does not starve."
                        .to_string(),
                correction_applied: false,
                before_after: None,
            });
        }
    }

    // 2. Network path bottlenecks (measured RTT / Jitter / Loss)
    if let Some(n) = net {
        if let Some(loss) = n.packet_loss_pct {
            if loss >= 1.5 {
                events.push(StutterEvent {
                    timestamp_epoch_ms: ts,
                    cause: StutterCause::NetworkPacketLoss,
                    confidence: ConfidenceLevel::High,
                    observed_metric: format!("packet_loss_pct={loss:.2}% on {}", n.path_id),
                    recommended_correction:
                        "Lower bitrate to 6-8 Mbps, move closer to router, or failover to Ethernet / verified healthy path."
                            .to_string(),
                    correction_applied: false,
                    before_after: None,
                });
            }
        }
        if let Some(jit) = n.jitter_ms {
            if jit >= 20.0 {
                events.push(StutterEvent {
                    timestamp_epoch_ms: ts,
                    cause: StutterCause::NetworkJitter,
                    confidence: ConfidenceLevel::High,
                    observed_metric: format!("jitter_ms={jit:.1}ms on {}", n.path_id),
                    recommended_correction:
                        "Keep Audio FX ON in Moonlight, switch to Smooth profile (~8 Mbps), or evaluate Wired Ethernet / 5 GHz."
                            .to_string(),
                    correction_applied: false,
                    before_after: None,
                });
            }
        }
        if let Some(p95) = n.p95_rtt_ms {
            if p95 >= 80.0 && n.jitter_ms.unwrap_or(0.0) < 20.0 {
                events.push(StutterEvent {
                    timestamp_epoch_ms: ts,
                    cause: StutterCause::NetworkCongestion,
                    confidence: ConfidenceLevel::Medium,
                    observed_metric: format!("p95_rtt_ms={p95:.1}ms on {}", n.path_id),
                    recommended_correction:
                        "Reduce stream bitrate or check other bandwidth-heavy traffic on shared 2.4 GHz Wi-Fi."
                            .to_string(),
                    correction_applied: false,
                    before_after: None,
                });
            }
        }
    }

    // 3. Optional client overlay telemetry mapping (Android Moonlight)
    if let Some(c) = client {
        if let Some(dec) = c.decode_time_ms {
            if dec >= 16.0 {
                events.push(StutterEvent {
                    timestamp_epoch_ms: ts,
                    cause: StutterCause::ClientDecoderBottleneck,
                    confidence: ConfidenceLevel::High,
                    observed_metric: format!("client_decode_time_ms={dec:.1}ms"),
                    recommended_correction:
                        "Reduce stream resolution/FPS from 1440p to 1080p for the phone's MediaCodec decoder."
                            .to_string(),
                    correction_applied: false,
                    before_after: None,
                });
            }
        }
        if let Some(ren) = c.render_time_ms {
            if ren >= 14.0 {
                events.push(StutterEvent {
                    timestamp_epoch_ms: ts,
                    cause: StutterCause::ClientRenderBottleneck,
                    confidence: ConfidenceLevel::Medium,
                    observed_metric: format!("client_render_time_ms={ren:.1}ms"),
                    recommended_correction:
                        "Set Moonlight frame pacing to Balanced or Lowest Latency and ensure phone thermal throttling is clear."
                            .to_string(),
                    correction_applied: false,
                    before_after: None,
                });
            }
        }
        if c.audio_drops.is_some_and(|d| d > 0) || c.pending_audio_ms.is_some_and(|ms| ms >= 80) {
            let drops_str = c
                .audio_drops
                .map_or_else(|| "none".to_string(), |d| d.to_string());
            let pending_str = c
                .pending_audio_ms
                .map_or_else(|| "none".to_string(), |ms| ms.to_string());
            events.push(StutterEvent {
                timestamp_epoch_ms: ts,
                cause: StutterCause::AudioBufferUnderrun,
                confidence: ConfidenceLevel::High,
                observed_metric: format!(
                    "client_audio_drops={drops_str}, pending_audio_ms={pending_str}"
                ),
                recommended_correction:
                    "Enable Moonlight Audio FX = ON and cap bitrate at 8-10 Mbps on 2.4 GHz Wi-Fi."
                        .to_string(),
                correction_applied: false,
                before_after: None,
            });
        }
        if let Some(skin_c) = c.client_skin_temp_c {
            let throttle_c = c.client_skin_throttle_c.unwrap_or(43.0);
            if skin_c >= (throttle_c - 0.5) {
                events.push(StutterEvent {
                    timestamp_epoch_ms: ts,
                    cause: StutterCause::ThermalOrPowerThrottling,
                    confidence: if skin_c >= (throttle_c - 0.1) {
                        ConfidenceLevel::High
                    } else {
                        ConfidenceLevel::Medium
                    },
                    observed_metric: format!(
                        "client_skin_temp_c={skin_c:.3}C (throttle_c={throttle_c:.1}C)"
                    ),
                    recommended_correction:
                        "Phone skin temperature is near thermal throttling limit; lower stream bitrate/FPS or avoid discharging below 20% while gaming."
                            .to_string(),
                    correction_applied: false,
                    before_after: None,
                });
            }
        }
    }

    // 4. Honest disconnect / audio health signals
    if host.controller_connected == Some(false) {
        events.push(StutterEvent {
            timestamp_epoch_ms: ts,
            cause: StutterCause::ControllerDisconnect,
            confidence: ConfidenceLevel::High,
            observed_metric: "controller_connected=false".to_string(),
            recommended_correction:
                "Check USB OTG cable seating; reset virtual gamepad state cleanly on reconnect to avoid stuck inputs."
                    .to_string(),
            correction_applied: false,
            before_after: None,
        });
    }
    if !host.vb_cable_available && (host.stream_active_udp || client.is_some()) {
        events.push(StutterEvent {
            timestamp_epoch_ms: ts,
            cause: StutterCause::AudioBufferUnderrun,
            confidence: ConfidenceLevel::Medium,
            observed_metric: "vb_cable_available=false (during stream)".to_string(),
            recommended_correction:
                "Verify VB-CABLE virtual audio sink is present and configured in sunshine.conf."
                    .to_string(),
            correction_applied: false,
            before_after: None,
        });
    }

    // 5. Real Sunshine runtime anomalies missed by coarse 5-second GPU utilization averages
    if let Some(diag) = sunshine_diag {
        if diag.nvenc_encode_timeout_count > 0
            || (diag.max_concurrent_sessions > 1 && diag.encoder_recreate_count > 0)
        {
            let recommendation = if diag.max_concurrent_sessions <= 1
                && diag.hdr_capture_format_detected
            {
                "Single-client startup/HDR encoder timeout detected on DXGI_FORMAT_R16G16B16A16_FLOAT; disable Windows Auto HDR or lock SDR capture before launching high-VRAM games on GTX 1650."
            } else {
                "Limit streaming to 1 active Moonlight client at a time on GTX 1650 and disable Windows Auto HDR if encoder timeouts coincide with Display 4125 mode switches."
            };
            events.push(StutterEvent {
                timestamp_epoch_ms: ts,
                cause: StutterCause::NvencEncodingBottleneck,
                confidence: ConfidenceLevel::High,
                observed_metric: format!(
                    "nvenc_encode_timeout_count={}, encoder_recreate_count={}, max_concurrent_sessions={}, hdr_capture={}",
                    diag.nvenc_encode_timeout_count,
                    diag.encoder_recreate_count,
                    diag.max_concurrent_sessions,
                    diag.hdr_capture_format_detected
                ),
                recommended_correction: recommendation.to_string(),
                correction_applied: false,
                before_after: None,
            });
        }
        if diag.wsasend_enobufs_count > 0 {
            events.push(StutterEvent {
                timestamp_epoch_ms: ts,
                cause: StutterCause::NetworkCongestion,
                confidence: ConfidenceLevel::High,
                observed_metric: format!(
                    "wsasend_enobufs_10055_count={}, max_concurrent_sessions={}",
                    diag.wsasend_enobufs_count, diag.max_concurrent_sessions
                ),
                recommended_correction:
                    "Kernel UDP send buffer exhausted (WSAENOBUFS 10055): disconnect secondary concurrent stream and cap 2.4 GHz Wi-Fi bitrate to <= 8 Mbps."
                        .to_string(),
                correction_applied: false,
                before_after: None,
            });
        }
        if diag.ping_timeout_disconnect_count > 0 {
            events.push(StutterEvent {
                timestamp_epoch_ms: ts,
                cause: StutterCause::NetworkPacketLoss,
                confidence: ConfidenceLevel::High,
                observed_metric: format!(
                    "ping_timeout_disconnect_count={}, wsasend_einval_10022_count={}",
                    diag.ping_timeout_disconnect_count, diag.wsasend_einval_count
                ),
                recommended_correction:
                    "Sunshine aborted the client session due to Ping Timeout; eliminate competing dual 0.0.0.0/0 routes (USB RNDIS + Wi-Fi) or reduce 2.4 GHz congestion."
                        .to_string(),
                correction_applied: false,
                before_after: None,
            });
        }
    }

    // 6. Explicit Unknown / InsufficientData fallback when degraded stream or missing telemetry has no trigger
    let stream_fps_degraded = client
        .and_then(|c| c.stream_fps)
        .is_some_and(|fps| fps > 0.0 && fps < 45.0);
    let core_telemetry_missing = host.cpu_total_pct.is_none()
        && host.gpu_util_pct.is_none()
        && net.is_none()
        && client.is_none();

    if events.is_empty() && (stream_fps_degraded || core_telemetry_missing) {
        events.push(StutterEvent {
            timestamp_epoch_ms: ts,
            cause: StutterCause::Unknown,
            confidence: ConfidenceLevel::InsufficientData,
            observed_metric: format!(
                "stream_fps={:?}, cpu={:?}, gpu={:?}, net_present={}, client_present={}",
                client.and_then(|c| c.stream_fps),
                host.cpu_total_pct,
                host.gpu_util_pct,
                net.is_some(),
                client.is_some()
            ),
            recommended_correction:
                "Capture synchronized 1s host soak CSV, Sunshine log, and Moonlight performance overlay before attributing root cause."
                    .to_string(),
            correction_applied: false,
            before_after: None,
        });
    }

    events
}

/// Evaluates a chronological series of samples for gradual thermal, VRAM, or network drift
/// that precedes sudden frame-pacing collapse in 20–30+ minute sessions.
pub fn detect_gradual_degradation(
    host_samples: &[HostTelemetrySample],
    net_samples: &[NetworkProbeSample],
) -> Vec<StutterEvent> {
    let mut events = Vec::new();
    if host_samples.len() >= 6 {
        let third = host_samples.len() / 3;
        let head = &host_samples[..third];
        let tail = &host_samples[host_samples.len() - third..];
        let latest_ts = host_samples.last().map_or(0, |s| s.timestamp_epoch_ms);

        let avg = |vals: Vec<f32>| -> Option<f32> {
            if vals.is_empty() {
                None
            } else {
                Some(vals.iter().sum::<f32>() / vals.len() as f32)
            }
        };

        let temp_head = avg(head.iter().filter_map(|s| s.gpu_temp_c).collect());
        let temp_tail = avg(tail.iter().filter_map(|s| s.gpu_temp_c).collect());
        if let (Some(t0), Some(t1)) = (temp_head, temp_tail) {
            if (t1 - t0) >= 10.0 && t1 >= 78.0 {
                events.push(StutterEvent {
                    timestamp_epoch_ms: latest_ts,
                    cause: StutterCause::ThermalOrPowerThrottling,
                    confidence: ConfidenceLevel::Medium,
                    observed_metric: format!("gradual_gpu_temp_drift={t0:.1}C->{t1:.1}C"),
                    recommended_correction:
                        "Gradual thermal creep observed across session; verify GPU fan curve and chassis ventilation before thermal limit."
                            .to_string(),
                    correction_applied: false,
                    before_after: None,
                });
            }
        }

        let vram_head = avg(head.iter().filter_map(|s| s.vram_pressure_pct).collect());
        let vram_tail = avg(tail.iter().filter_map(|s| s.vram_pressure_pct).collect());
        if let (Some(v0), Some(v1)) = (vram_head, vram_tail) {
            if (v1 - v0) >= 15.0 && v1 >= 82.0 {
                events.push(StutterEvent {
                    timestamp_epoch_ms: latest_ts,
                    cause: StutterCause::VramPressure,
                    confidence: ConfidenceLevel::Medium,
                    observed_metric: format!("gradual_vram_creep={v0:.1}%->{v1:.1}%"),
                    recommended_correction:
                        "Gradual VRAM growth detected over sustained play; reduce game texture pool size to keep GTX 1650 below 85%."
                            .to_string(),
                    correction_applied: false,
                    before_after: None,
                });
            }
        }
    }

    if net_samples.len() >= 6 {
        let third = net_samples.len() / 3;
        let head = &net_samples[..third];
        let tail = &net_samples[net_samples.len() - third..];
        let jit0: Vec<f32> = head.iter().filter_map(|n| n.jitter_ms).collect();
        let jit1: Vec<f32> = tail.iter().filter_map(|n| n.jitter_ms).collect();
        if !jit0.is_empty() && !jit1.is_empty() {
            let j0 = jit0.iter().sum::<f32>() / jit0.len() as f32;
            let j1 = jit1.iter().sum::<f32>() / jit1.len() as f32;
            if (j1 - j0) >= 12.0 && j1 >= 18.0 {
                let latest_ts = host_samples.last().map_or(0, |s| s.timestamp_epoch_ms);
                events.push(StutterEvent {
                    timestamp_epoch_ms: latest_ts,
                    cause: StutterCause::NetworkJitter,
                    confidence: ConfidenceLevel::Medium,
                    observed_metric: format!("gradual_jitter_drift={j0:.1}ms->{j1:.1}ms"),
                    recommended_correction:
                        "Wi-Fi jitter climbed over the session; avoid concurrent uploads/clients on 2.4 GHz or move to Ethernet/5 GHz."
                            .to_string(),
                    correction_applied: false,
                    before_after: None,
                });
            }
        }
    }

    events
}

/// Bounded ring buffer storing diagnostic stutter events with JSON/CSV export.
#[derive(Debug, Default)]
pub struct StutterHistory {
    max_events: usize,
    events: VecDeque<StutterEvent>,
}

impl StutterHistory {
    pub fn with_capacity(max_events: usize) -> Self {
        Self {
            max_events: max_events.max(16),
            events: VecDeque::new(),
        }
    }

    pub fn push_all(&mut self, items: impl IntoIterator<Item = StutterEvent>) {
        for item in items {
            if self.events.len() >= self.max_events {
                self.events.pop_front();
            }
            self.events.push_back(item);
        }
    }

    pub fn events(&self) -> Vec<StutterEvent> {
        self.events.iter().cloned().collect()
    }

    pub fn export_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.events())
    }

    pub fn export_csv(&self) -> String {
        let mut out = String::from(
            "timestamp_epoch_ms,cause,confidence,observed_metric,recommended_correction,correction_applied,before_after\n",
        );
        for ev in &self.events {
            let esc = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
            let ba = ev.before_after.as_deref().unwrap_or("");
            out.push_str(&format!(
                "{},{},{},{},{},{},{}\n",
                ev.timestamp_epoch_ms,
                serde_json::to_string(&ev.cause)
                    .unwrap_or_default()
                    .trim_matches('"'),
                serde_json::to_string(&ev.confidence)
                    .unwrap_or_default()
                    .trim_matches('"'),
                esc(&ev.observed_metric),
                esc(&ev.recommended_correction),
                ev.correction_applied,
                esc(ba),
            ));
        }
        out
    }
}
