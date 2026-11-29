//! Stutter root-cause classification engine with confidence scoring and JSON/CSV export.
//! Never guesses a network cause when telemetry shows GPU, VRAM, NVENC, or client bottlenecks.

use crate::telemetry::{ClientOverlayMetrics, HostTelemetrySample, NetworkProbeSample};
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
        if let Some(drops) = c.audio_drops {
            if drops > 0 {
                events.push(StutterEvent {
                    timestamp_epoch_ms: ts,
                    cause: StutterCause::AudioBufferUnderrun,
                    confidence: ConfidenceLevel::High,
                    observed_metric: format!("client_audio_drops={drops}"),
                    recommended_correction:
                        "Enable Moonlight Audio FX = ON and cap bitrate at 8-10 Mbps on 2.4 GHz Wi-Fi."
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
    if !host.vb_cable_available {
        events.push(StutterEvent {
            timestamp_epoch_ms: ts,
            cause: StutterCause::AudioBufferUnderrun,
            confidence: ConfidenceLevel::Medium,
            observed_metric: "vb_cable_available=false".to_string(),
            recommended_correction:
                "Verify VB-CABLE virtual audio sink is present and configured in sunshine.conf."
                    .to_string(),
            correction_applied: false,
            before_after: None,
        });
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
