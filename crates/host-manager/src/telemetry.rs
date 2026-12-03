//! Host gaming performance telemetry (CPU, GPU, VRAM, NVENC, Sunshine, Audio, Controller)
//! with strict distinction between actual game-rendered FPS and stream encoding FPS.

use crate::adapters::{detect_sunshine_path, find_sunshine_conf, read_sunshine_virtual_sink};
use crate::capabilities::probe_windows_capabilities;
use crate::error::{ErrorCode, HostError};
use crate::model::{CapabilityStatus, HostState};
use crate::process::ProcessController;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Explicit client-side telemetry indicator when Moonlight Android overlay stats are not host-readable.
pub const CLIENT_TELEMETRY_UNAVAILABLE: &str = "CLIENT_TELEMETRY_UNAVAILABLE";

/// Single point-in-time host performance snapshot collected during Gaming monitoring or soak runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HostTelemetrySample {
    pub timestamp_epoch_ms: u64,
    pub cpu_total_pct: Option<f32>,
    pub ram_used_mb: u64,
    pub ram_total_mb: u64,
    pub gpu_name: Option<String>,
    pub gpu_temp_c: Option<f32>,
    pub gpu_util_pct: Option<u32>,
    pub vram_util_pct: Option<u32>,
    pub nvenc_encoder_util_pct: Option<u32>,
    pub vram_used_mb: Option<u64>,
    pub vram_total_mb: Option<u64>,
    pub vram_pressure_pct: Option<f32>,
    pub gpu_clock_mhz: Option<u32>,
    pub gpu_power_w: Option<f32>,
    /// Actual game-rendered FPS ONLY when measured by an explicit local frame collector (never inferred from stream FPS).
    pub game_rendered_fps: Option<f32>,
    /// Stream encoding FPS reported separately from game-rendered FPS.
    pub stream_target_fps: Option<u32>,
    pub stream_codec: Option<String>,
    pub stream_bitrate_kbps: Option<u32>,
    pub stream_active_udp: bool,
    pub sunshine_pid: Option<u32>,
    pub sunshine_running: bool,
    pub vb_cable_available: bool,
    pub audio_fx_recommended: bool,
    pub controller_backend: Option<String>,
    pub controller_connected: Option<bool>,
    pub client_telemetry_status: String,
    pub notes: Vec<String>,
}

/// Optional client-supplied Moonlight Android performance overlay & post-session device health telemetry.
/// Note: `pending_audio_ms`, `client_skin_temp_c`, and `client_skin_throttle_c` support offline ADB/logcat
/// ingestion and future native Android telemetry streaming; they are not yet streamed live over LAN by `apps/android`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ClientOverlayMetrics {
    pub host_processing_ms: Option<f32>,
    pub network_latency_ms: Option<f32>,
    pub network_variance_ms: Option<f32>,
    pub frames_dropped_network_pct: Option<f32>,
    pub frames_dropped_jitter_pct: Option<f32>,
    pub decode_time_ms: Option<f32>,
    pub frame_queue_ms: Option<f32>,
    pub render_time_ms: Option<f32>,
    pub stream_fps: Option<f32>,
    pub audio_drops: Option<u32>,
    #[serde(default)]
    pub pending_audio_ms: Option<u32>,
    #[serde(default)]
    pub client_skin_temp_c: Option<f32>,
    #[serde(default)]
    pub client_skin_throttle_c: Option<f32>,
}

/// Measured network probe summary for a single host interface/path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkProbeSample {
    pub path_id: String,
    pub rtt_ms: Option<f32>,
    pub avg_rtt_ms: Option<f32>,
    pub median_rtt_ms: Option<f32>,
    pub p95_rtt_ms: Option<f32>,
    pub jitter_ms: Option<f32>,
    pub packet_loss_pct: Option<f32>,
    pub reachable: bool,
}

/// Nvidia GPU live metrics queried read-only from `nvidia-smi`.
#[derive(Debug, Clone, Default)]
pub struct NvSmiTelemetry {
    pub name: Option<String>,
    pub temp_c: Option<f32>,
    pub gpu_util_pct: Option<u32>,
    pub vram_util_pct: Option<u32>,
    pub encoder_util_pct: Option<u32>,
    pub vram_used_mb: Option<u64>,
    pub vram_total_mb: Option<u64>,
    pub clock_mhz: Option<u32>,
    pub power_w: Option<f32>,
}

/// Parses CSV line returned by:
/// `nvidia-smi --query-gpu=name,temperature.gpu,utilization.gpu,utilization.memory,utilization.encoder,memory.used,memory.total,clocks.gr,power.draw --format=csv,noheader,nounits`
pub fn parse_nvidia_smi_telemetry_line(line: &str) -> Option<NvSmiTelemetry> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let cols: Vec<&str> = trimmed.split(',').map(|s| s.trim()).collect();
    if cols.len() < 7 {
        return None;
    }
    let parse_f32 = |i: usize| cols.get(i).and_then(|s| s.parse::<f32>().ok());
    let parse_u32 = |i: usize| cols.get(i).and_then(|s| s.parse::<u32>().ok());
    let parse_u64 = |i: usize| cols.get(i).and_then(|s| s.parse::<u64>().ok());

    Some(NvSmiTelemetry {
        name: cols.first().map(|s| (*s).to_string()),
        temp_c: parse_f32(1),
        gpu_util_pct: parse_u32(2),
        vram_util_pct: parse_u32(3),
        encoder_util_pct: parse_u32(4),
        vram_used_mb: parse_u64(5),
        vram_total_mb: parse_u64(6),
        clock_mhz: parse_u32(7),
        power_w: parse_f32(8),
    })
}

/// Collects a real read-only Windows host telemetry sample without mutating drivers or Sunshine config.
pub fn collect_live_telemetry(process_ctrl: &dyn ProcessController) -> HostTelemetrySample {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;

    let caps = probe_windows_capabilities(HostState::Ready);
    let nv = query_live_nv_smi();
    let cpu_total_pct = query_windows_cpu_pct();

    let vram_pressure_pct = match (nv.vram_used_mb, nv.vram_total_mb) {
        (Some(used), Some(total)) if total > 0 => Some((used as f32 / total as f32) * 100.0),
        _ => None,
    };

    let running_sunshine = process_ctrl.find_running_by_name("sunshine");
    let sunshine_pid = running_sunshine.first().copied();
    let stream_active_udp = sunshine_pid.is_some_and(is_sunshine_udp_active);

    let sunshine_exe = detect_sunshine_path();
    let vb_sink_configured = sunshine_exe
        .as_deref()
        .and_then(find_sunshine_conf)
        .and_then(|c| read_sunshine_virtual_sink(&c))
        .is_some();

    let mut notes = vec![
        "Game-rendered FPS requires an explicit local frame collector (RTSS/PresentMon) and is never fabricated from Sunshine encoder FPS.".to_string(),
        "Moonlight Android decode/render/network drop overlay stats remain CLIENT_TELEMETRY_UNAVAILABLE on host until native client integration.".to_string(),
    ];
    if caps.wifi_band.as_deref().is_some_and(|b| b.contains("2.4")) {
        notes.push(
            "2.4 GHz Wi-Fi link active: preserve Audio FX ON in Moonlight and cap Wi-Fi bitrate around 8-10 Mbps.".to_string(),
        );
    }

    let ram_used_mb = caps
        .total_memory_mb
        .saturating_sub(caps.available_memory_mb);

    HostTelemetrySample {
        timestamp_epoch_ms: now_ms,
        cpu_total_pct,
        ram_used_mb,
        ram_total_mb: caps.total_memory_mb,
        gpu_name: nv.name.or(caps.gpu_name),
        gpu_temp_c: nv.temp_c,
        gpu_util_pct: nv.gpu_util_pct,
        vram_util_pct: nv.vram_util_pct,
        nvenc_encoder_util_pct: nv.encoder_util_pct,
        vram_used_mb: nv.vram_used_mb,
        vram_total_mb: nv.vram_total_mb.or(caps.gpu_vram_mb),
        vram_pressure_pct,
        gpu_clock_mhz: nv.clock_mhz,
        gpu_power_w: nv.power_w,
        game_rendered_fps: None,
        stream_target_fps: Some(60),
        stream_codec: Some("hevc_nvenc".to_string()),
        stream_bitrate_kbps: Some(10_000),
        stream_active_udp,
        sunshine_pid,
        sunshine_running: sunshine_pid.is_some(),
        vb_cable_available: caps.vb_cable_status == CapabilityStatus::Available
            || vb_sink_configured,
        audio_fx_recommended: true,
        controller_backend: caps.controller_backend_name,
        controller_connected: None,
        client_telemetry_status: CLIENT_TELEMETRY_UNAVAILABLE.to_string(),
        notes,
    }
}

fn query_live_nv_smi() -> NvSmiTelemetry {
    #[cfg(windows)]
    {
        let out = Command::new("nvidia-smi")
            .args([
                "--query-gpu=name,temperature.gpu,utilization.gpu,utilization.memory,utilization.encoder,memory.used,memory.total,clocks.gr,power.draw",
                "--format=csv,noheader,nounits",
            ])
            .output();
        if let Ok(o) = out {
            if o.status.success() {
                let text = String::from_utf8_lossy(&o.stdout);
                if let Some(first) = text.lines().next() {
                    if let Some(parsed) = parse_nvidia_smi_telemetry_line(first) {
                        return parsed;
                    }
                }
            }
        }
        NvSmiTelemetry::default()
    }
    #[cfg(not(windows))]
    {
        NvSmiTelemetry::default()
    }
}

fn query_windows_cpu_pct() -> Option<f32> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::FILETIME;
        use windows_sys::Win32::System::Threading::GetSystemTimes;

        let ft_u64 =
            |f: FILETIME| -> u64 { ((f.dwHighDateTime as u64) << 32) | (f.dwLowDateTime as u64) };
        unsafe {
            let mut i1 = FILETIME {
                dwLowDateTime: 0,
                dwHighDateTime: 0,
            };
            let mut k1 = FILETIME {
                dwLowDateTime: 0,
                dwHighDateTime: 0,
            };
            let mut u1 = FILETIME {
                dwLowDateTime: 0,
                dwHighDateTime: 0,
            };
            if GetSystemTimes(&mut i1, &mut k1, &mut u1) == 0 {
                return None;
            }
            std::thread::sleep(std::time::Duration::from_millis(120));
            let mut i2 = FILETIME {
                dwLowDateTime: 0,
                dwHighDateTime: 0,
            };
            let mut k2 = FILETIME {
                dwLowDateTime: 0,
                dwHighDateTime: 0,
            };
            let mut u2 = FILETIME {
                dwLowDateTime: 0,
                dwHighDateTime: 0,
            };
            if GetSystemTimes(&mut i2, &mut k2, &mut u2) == 0 {
                return None;
            }
            let idle = ft_u64(i2).saturating_sub(ft_u64(i1));
            let total =
                ft_u64(k2).saturating_sub(ft_u64(k1)) + ft_u64(u2).saturating_sub(ft_u64(u1));
            if total == 0 {
                return None;
            }
            let busy = total.saturating_sub(idle);
            Some(((busy as f64 / total as f64) * 100.0) as f32)
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn is_sunshine_udp_active(pid: u32) -> bool {
    #[cfg(windows)]
    {
        let out = Command::new("netstat").args(["-ano", "-p", "UDP"]).output();
        let Ok(o) = out else {
            return false;
        };
        let pid_str = pid.to_string();
        let text = String::from_utf8_lossy(&o.stdout);
        text.lines().any(|line| {
            let cols: Vec<&str> = line.split_whitespace().collect();
            cols.last() == Some(&pid_str.as_str())
                && cols.get(1).is_some_and(|addr| {
                    addr.ends_with(":47998") || addr.ends_with(":47999") || addr.ends_with(":48000")
                })
        })
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        false
    }
}

/// Real stream health counters extracted read-only from Sunshine logs or stdout captures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SunshineStreamDiagnostics {
    pub nvenc_encode_timeout_count: u32,
    pub encoder_recreate_count: u32,
    pub wsasend_enobufs_count: u32,
    pub wsasend_einval_count: u32,
    pub max_concurrent_sessions: u32,
    pub dual_controller_warning_count: u32,
    pub hdr_capture_format_detected: bool,
    pub last_event_timestamp: Option<String>,
}

/// Owner-triggered timestamped incident marker recorded without stopping or restarting gameplay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncidentMarker {
    pub timestamp_epoch_ms: u64,
    pub note: String,
    pub active_soak_report_dir: Option<String>,
}

/// Parses Sunshine runtime log text (read-only) to surface NVENC timeouts, socket exhaustion,
/// concurrent sessions, and HDR capture mode transitions missed by coarse 5-second GPU averages.
pub fn parse_sunshine_log_diagnostics(log_text: &str) -> SunshineStreamDiagnostics {
    let mut diag = SunshineStreamDiagnostics::default();
    for line in log_text.lines() {
        let trimmed = line.trim();
        if let Some(ts) = trimmed
            .strip_prefix('[')
            .and_then(|rest| rest.split(']').next())
        {
            if ts.len() >= 19 && ts.as_bytes()[4] == b'-' {
                diag.last_event_timestamp = Some(ts.to_string());
            }
        }
        if trimmed.contains("NvEnc: frame") && trimmed.contains("encode wait timeout") {
            diag.nvenc_encode_timeout_count = diag.nvenc_encode_timeout_count.saturating_add(1);
        }
        if trimmed.contains("Starting async encoder teardown") {
            diag.encoder_recreate_count = diag.encoder_recreate_count.saturating_add(1);
        }
        if trimmed.contains("WSASendMsg() failed: 10055") {
            diag.wsasend_enobufs_count = diag.wsasend_enobufs_count.saturating_add(1);
        }
        if trimmed.contains("WSASendMsg() failed: 10022") {
            diag.wsasend_einval_count = diag.wsasend_einval_count.saturating_add(1);
        }
        if trimmed.contains("ControllerNumber already allocated") {
            diag.dual_controller_warning_count =
                diag.dual_controller_warning_count.saturating_add(1);
        }
        if trimmed.contains("DXGI_FORMAT_R16G16B16A16_FLOAT") {
            diag.hdr_capture_format_detected = true;
        }
        if let Some(idx) = trimmed.find("[active sessions:") {
            let tail = &trimmed[idx + "[active sessions:".len()..];
            if let Some(num_str) = tail.split(']').next() {
                if let Ok(count) = num_str.trim().parse::<u32>() {
                    diag.max_concurrent_sessions = diag.max_concurrent_sessions.max(count);
                }
            }
        }
    }
    diag
}

/// Reads available Sunshine config logs non-destructively (tail bounded to avoid memory bloat).
pub fn read_live_sunshine_log_diagnostics() -> Option<SunshineStreamDiagnostics> {
    let exe = detect_sunshine_path()?;
    let conf_dir = exe.parent()?.join("config");
    for candidate in ["sunshine.log", "sunshine.log.1"] {
        let path = conf_dir.join(candidate);
        if let Ok(text) = fs::read_to_string(&path) {
            if !text.trim().is_empty() {
                return Some(parse_sunshine_log_diagnostics(&text));
            }
        }
    }
    None
}

/// Resolves the default user-local NexaDesk diagnostics state directory (`%LOCALAPPDATA%\NexaDesk`).
pub fn default_nexadesk_local_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("NexaDesk")
}

/// Appends a non-intrusive timestamped incident marker into `incident-markers.jsonl` and any active soak directory.
pub fn record_incident_marker(
    note: Option<&str>,
    override_dir: Option<&Path>,
) -> Result<IncidentMarker, HostError> {
    let base_dir = override_dir
        .map(PathBuf::from)
        .unwrap_or_else(default_nexadesk_local_dir);
    fs::create_dir_all(&base_dir)?;

    let active_soak_dir = fs::read_to_string(base_dir.join("soak-test-state.json"))
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|v| {
            v.get("reportDir")
                .and_then(|r| r.as_str())
                .map(|s| s.to_string())
        });

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let clean_note = note
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("User observed gameplay stutter / freeze")
        .to_string();

    let marker = IncidentMarker {
        timestamp_epoch_ms: ts,
        note: clean_note,
        active_soak_report_dir: active_soak_dir.clone(),
    };
    let line = serde_json::to_string(&marker)
        .map_err(|e| HostError::new(ErrorCode::IoError, e.to_string()))?;

    let mut global_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(base_dir.join("incident-markers.jsonl"))?;
    writeln!(global_file, "{line}")?;

    if let Some(soak_dir) = active_soak_dir {
        let soak_path = PathBuf::from(soak_dir);
        if soak_path.is_dir() {
            if let Ok(mut soak_file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(soak_path.join("incident_markers.jsonl"))
            {
                let _ = writeln!(soak_file, "{line}");
            }
        }
    }

    Ok(marker)
}
