//! Read-only Windows capability discovery (Stage 3.3).
//! Separates hardware/OS capability detection from runtime engine health.

use crate::adapters::{
    detect_desktop_agent_path, detect_sunshine_path, find_sunshine_conf, read_sunshine_virtual_sink,
};
use crate::model::{
    CapabilityStatus, EngineCapabilitySummary, EngineHealth, EngineMode, HostState,
    WindowsCapabilityReport,
};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Lightweight LAN/profile snapshot returned by fast status polls without blocking on heavy GPU/HDR probes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeNetworkSummary {
    pub active_lan_ip: Option<String>,
    pub firewall_profile: Option<String>,
    pub firewall_public_exposure_warning: bool,
    pub limitations: Vec<String>,
}

/// Abstract capability probe trait allowing deterministic tests without live Windows hardware.
pub trait CapabilityProbe: Send + Sync {
    fn probe(&self, host_state: HostState) -> WindowsCapabilityReport;

    /// Fast network & policy summary for status polling and session startup.
    fn probe_fast_network(&self, host_state: HostState) -> RuntimeNetworkSummary {
        let caps = self.probe(host_state);
        RuntimeNetworkSummary {
            active_lan_ip: caps.active_lan_ip,
            firewall_profile: caps.firewall_profile,
            firewall_public_exposure_warning: caps.firewall_public_exposure_warning,
            limitations: caps.limitations,
        }
    }
}

/// Live Windows 11 read-only capability probe. Never installs drivers or edits firewall/HDR.
#[derive(Debug, Default)]
pub struct WindowsCapabilityProbe;

static FAST_NET_CACHE: OnceLock<Mutex<Option<(Instant, RuntimeNetworkSummary)>>> = OnceLock::new();

impl CapabilityProbe for WindowsCapabilityProbe {
    fn probe(&self, host_state: HostState) -> WindowsCapabilityReport {
        probe_windows_capabilities(host_state)
    }

    fn probe_fast_network(&self, _host_state: HostState) -> RuntimeNetworkSummary {
        let cache = FAST_NET_CACHE.get_or_init(|| Mutex::new(None));
        if let Ok(guard) = cache.lock() {
            if let Some((at, cached)) = &*guard {
                if at.elapsed() < Duration::from_secs(5) {
                    return cached.clone();
                }
            }
        }

        let (_adapter, active_lan_ip, firewall_profile) = detect_active_lan_and_profile();
        let is_public = firewall_profile.as_deref() == Some("Public");
        let mut limitations = vec![
            "ViGEmBus v1.22.0 is EOL and retained for Phase 2/3 test reference only; production target is Alia5/VIIPER.".to_string(),
            "macOS Host and MacBook Client remain DEFERRED due to unavailable Apple hardware.".to_string(),
        ];
        if is_public {
            limitations.push(
                "Active LAN network profile is currently Public; switch to Private for Sunshine Private/LocalSubnet rules."
                    .to_string(),
            );
        }

        let summary = RuntimeNetworkSummary {
            active_lan_ip,
            firewall_profile,
            firewall_public_exposure_warning: is_public,
            limitations,
        };
        if let Ok(mut guard) = cache.lock() {
            *guard = Some((Instant::now(), summary.clone()));
        }
        summary
    }
}

/// Runs read-only system probes on Windows 11 and returns a manifest matching
/// `docs/phase-3/PHASE_3_HOST_CAPABILITY_SCHEMA.json`.
pub fn probe_windows_capabilities(host_state: HostState) -> WindowsCapabilityReport {
    let os_version = detect_os_version();
    let architecture = std::env::consts::ARCH.to_string();
    let (cpu_logical_cores, total_memory_mb, available_memory_mb) = detect_cpu_and_memory();

    let sunshine_path = detect_sunshine_path();
    let (gpu_name, gpu_driver, gpu_vram_mb, nvenc_status) = detect_gpu_and_nvenc();
    let (dxgi_hdr_support, display_hdr_active, display_count) =
        detect_dxgi_hdr_state(sunshine_path.as_deref());

    let (active_lan_adapter, active_lan_ip, firewall_profile) = detect_active_lan_and_profile();
    let (wifi_band, wifi_link_mbps) = detect_wifi_link();
    let (firewall_private_rules_status, firewall_public_exposure_warning) = detect_firewall_rules();

    let sunshine_install_status = if sunshine_path.is_some() {
        CapabilityStatus::Available
    } else {
        CapabilityStatus::Unavailable
    };
    let sunshine_running = !find_running_image_pids("sunshine.exe").is_empty();

    let desktop_path = detect_desktop_agent_path();
    let desktop_running = !find_running_image_pids("nexa-agent.exe").is_empty();

    let (vb_cable_status, audio_capture_endpoints) =
        detect_audio_endpoints(sunshine_path.as_deref());
    let (controller_backend_name, controller_backend_status) = detect_controller_backend();

    let mut permissions = BTreeMap::new();
    permissions.insert("screen_capture".to_string(), "granted".to_string());
    permissions.insert(
        "audio_loopback".to_string(),
        if vb_cable_status == CapabilityStatus::Available {
            "granted"
        } else {
            "not_determined"
        }
        .to_string(),
    );
    permissions.insert(
        "virtual_gamepad".to_string(),
        if controller_backend_status == CapabilityStatus::Detected {
            "granted"
        } else {
            "not_determined"
        }
        .to_string(),
    );

    let mut limitations = vec![
        "ViGEmBus v1.22.0 is EOL and retained for Phase 2/3 test reference only; production target is Alia5/VIIPER.".to_string(),
        "macOS Host and MacBook Client remain DEFERRED due to unavailable Apple hardware.".to_string(),
    ];
    if firewall_profile.as_deref() == Some("Public") {
        limitations.push("Active LAN network profile is currently Public; switch to Private for Sunshine Private/LocalSubnet rules.".to_string());
    }
    if firewall_public_exposure_warning {
        limitations
            .push("Unrestricted Public Sunshine Windows Firewall rules detected.".to_string());
    }
    if wifi_band.as_deref() == Some("2.4 GHz") {
        limitations.push("Wi-Fi adapter is on 2.4 GHz (keep Moonlight Wi-Fi bitrate <= 10 Mbps with Audio FX ON).".to_string());
    }

    let sunshine_sink = sunshine_path
        .as_deref()
        .and_then(find_sunshine_conf)
        .and_then(|p| read_sunshine_virtual_sink(&p));

    let mut audio_caps = vec!["system".to_string()];
    if sunshine_sink.is_some() || vb_cable_status == CapabilityStatus::Available {
        audio_caps.push("virtual_sink".to_string());
    }

    let engines = vec![
        EngineCapabilitySummary {
            engine_id: "sunshine".to_string(),
            version: "v2026.914.233613-lite".to_string(),
            upstream_commit: "738edb646494753fed1a4e4155389ae8e6e11fba".to_string(),
            mode: EngineMode::Gaming,
            available: sunshine_path.is_some(),
            health: if sunshine_running {
                EngineHealth::Healthy
            } else {
                EngineHealth::NotRunning
            },
            capture: vec!["display".to_string()],
            audio: audio_caps,
            encoder_backends: if nvenc_status == CapabilityStatus::Supported {
                vec!["hevc_nvenc".to_string(), "h264_nvenc".to_string()]
            } else {
                Vec::new()
            },
            input: vec![
                "keyboard".to_string(),
                "mouse".to_string(),
                "virtual_gamepad".to_string(),
            ],
            virtual_gamepad_backend: controller_backend_name.clone(),
            virtual_gamepad_license_status: Some(
                "EOL BSD-3-Clause (Phase 2/3 test only; Alia5/VIIPER target)".to_string(),
            ),
        },
        EngineCapabilitySummary {
            engine_id: "other".to_string(),
            version: "v0.1.48-nexa-agent".to_string(),
            upstream_commit: "1aec0cbb244bdfe7c84bae6a32bf17a304156327".to_string(),
            mode: EngineMode::Desktop,
            available: desktop_path.is_some(),
            health: if desktop_running {
                EngineHealth::Healthy
            } else {
                EngineHealth::NotRunning
            },
            capture: vec!["display".to_string()],
            audio: Vec::new(), // Browser viewer <video muted> lacks desktop audio upstream
            encoder_backends: vec!["h264_mf_or_nvenc".to_string()],
            input: vec!["keyboard".to_string(), "mouse".to_string()],
            virtual_gamepad_backend: None,
            virtual_gamepad_license_status: Some(
                "AGPL-3.0-or-later (Conditional: lacks HDR tone-map & browser audio)".to_string(),
            ),
        },
    ];

    WindowsCapabilityReport {
        schema_version: "1.0.0".to_string(),
        platform: if cfg!(windows) {
            "windows"
        } else {
            std::env::consts::OS
        }
        .to_string(),
        os_version,
        architecture,
        host_state,
        cpu_logical_cores,
        total_memory_mb,
        available_memory_mb,
        gpu_name,
        gpu_driver,
        gpu_vram_mb,
        nvenc_status,
        dxgi_hdr_support,
        display_hdr_active,
        display_count,
        active_lan_adapter,
        active_lan_ip,
        wifi_band,
        wifi_link_mbps,
        firewall_profile,
        firewall_private_rules_status,
        firewall_public_exposure_warning,
        sunshine_install_status,
        sunshine_running,
        vb_cable_status,
        audio_capture_endpoints,
        controller_backend_name,
        controller_backend_status,
        controller_production_target: "Alia5/VIIPER v0.9.0 (127.0.0.1 loopback)".to_string(),
        engines,
        permissions,
        limitations,
    }
}

fn detect_os_version() -> String {
    #[cfg(windows)]
    {
        let out = Command::new("cmd").args(["/C", "ver"]).output();
        if let Ok(o) = out {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if !s.is_empty() {
                return s;
            }
        }
        "Windows".to_string()
    }
    #[cfg(not(windows))]
    {
        std::env::consts::OS.to_string()
    }
}

fn detect_cpu_and_memory() -> (u32, u64, u64) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::{
            GetSystemInfo, GlobalMemoryStatusEx, MEMORYSTATUSEX, SYSTEM_INFO,
        };
        unsafe {
            let mut sys_info: SYSTEM_INFO = std::mem::zeroed();
            GetSystemInfo(&mut sys_info);
            let mut mem: MEMORYSTATUSEX = std::mem::zeroed();
            mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            let ok = GlobalMemoryStatusEx(&mut mem);
            if ok != 0 {
                return (
                    sys_info.dwNumberOfProcessors,
                    mem.ullTotalPhys / (1024 * 1024),
                    mem.ullAvailPhys / (1024 * 1024),
                );
            }
            (sys_info.dwNumberOfProcessors, 0, 0)
        }
    }
    #[cfg(not(windows))]
    {
        (1, 0, 0)
    }
}

fn detect_gpu_and_nvenc() -> (
    Option<String>,
    Option<String>,
    Option<u64>,
    CapabilityStatus,
) {
    #[cfg(windows)]
    {
        let out = Command::new("nvidia-smi")
            .args([
                "--query-gpu=name,driver_version,memory.total",
                "--format=csv,noheader,nounits",
            ])
            .output();
        let Ok(o) = out else {
            return (None, None, None, CapabilityStatus::Unavailable);
        };
        if !o.status.success() {
            return (None, None, None, CapabilityStatus::Error);
        }
        let line = String::from_utf8_lossy(&o.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if line.is_empty() {
            return (None, None, None, CapabilityStatus::Unavailable);
        }
        let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        let name = parts.first().map(|s| s.to_string());
        let drv = parts.get(1).map(|s| s.to_string());
        let vram = parts.get(2).and_then(|s| s.parse::<u64>().ok());
        let nvenc = match name.as_deref() {
            Some(n) if n.contains("NVIDIA") => CapabilityStatus::Supported,
            _ => CapabilityStatus::NotTested,
        };
        (name, drv, vram, nvenc)
    }
    #[cfg(not(windows))]
    {
        (None, None, None, CapabilityStatus::NotTested)
    }
}

fn detect_dxgi_hdr_state(
    sunshine_exe: Option<&Path>,
) -> (CapabilityStatus, CapabilityStatus, Option<u32>) {
    #[cfg(windows)]
    {
        let mut active_outputs = 0u32;
        if let Some(exe) = sunshine_exe {
            if let Some(dir) = exe.parent() {
                let dxgi_info = dir.join("tools").join("dxgi-info.exe");
                if dxgi_info.is_file() {
                    if let Ok(o) = Command::new(&dxgi_info).output() {
                        let text = String::from_utf8_lossy(&o.stdout);
                        for line in text.lines() {
                            if line.contains("AttachedToDesktop")
                                && line.to_ascii_lowercase().contains("yes")
                            {
                                active_outputs += 1;
                            }
                        }
                    }
                }
            }
        }

        let out = Command::new("reg")
            .args([
                "query",
                r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers\MonitorDataStore",
                "/s",
                "/v",
                "AdvancedColorEnabled",
            ])
            .output();
        let Ok(o) = out else {
            return (
                CapabilityStatus::NotTested,
                CapabilityStatus::NotTested,
                None,
            );
        };
        let text = String::from_utf8_lossy(&o.stdout);
        let mut reg_count = 0u32;
        let mut hdr_on = false;
        for line in text.lines() {
            if line.contains("AdvancedColorEnabled") {
                reg_count += 1;
                if line.trim_end().ends_with("0x1") {
                    hdr_on = true;
                }
            }
        }
        let display_count = if active_outputs > 0 {
            active_outputs
        } else {
            reg_count
        };
        let active = if hdr_on {
            CapabilityStatus::Detected
        } else if display_count > 0 {
            CapabilityStatus::Unavailable
        } else {
            CapabilityStatus::NotTested
        };
        (
            if display_count > 0 {
                CapabilityStatus::Available
            } else {
                CapabilityStatus::NotTested
            },
            active,
            if display_count > 0 {
                Some(display_count)
            } else {
                None
            },
        )
    }
    #[cfg(not(windows))]
    {
        let _ = sunshine_exe;
        (
            CapabilityStatus::NotTested,
            CapabilityStatus::NotTested,
            None,
        )
    }
}

fn detect_active_lan_and_profile() -> (Option<String>, Option<String>, Option<String>) {
    #[cfg(windows)]
    {
        let ps_cmd = "Get-NetAdapter | Where-Object { $_.Status -eq 'Up' -and $_.InterfaceDescription -notmatch 'Loopback|VirtualBox|VMware|Hyper-V|WSL|Bluetooth' } | ForEach-Object { $ip = (Get-NetIPAddress -InterfaceIndex $_.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue | Where-Object { $_.IPAddress -match '^(10\\.|192\\.168\\.|172\\.(1[6-9]|2[0-9]|3[0-1])\\.)' } | Select-Object -First 1 -ExpandProperty IPAddress); $prof = (Get-NetConnectionProfile -InterfaceIndex $_.ifIndex -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty NetworkCategory); if ($ip) { \"$($_.Name)|$ip|$prof\" } }";
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", ps_cmd])
            .output();
        if let Ok(o) = out {
            let text = String::from_utf8_lossy(&o.stdout);
            let mut chosen: Option<(String, String, String)> = None;
            for line in text.lines() {
                let parts: Vec<&str> = line.trim().split('|').collect();
                if parts.len() >= 3 {
                    let adapter = parts[0].to_string();
                    let ip = parts[1].to_string();
                    let prof = parts[2].to_string();
                    if adapter.eq_ignore_ascii_case("Wi-Fi") || chosen.is_none() {
                        chosen = Some((adapter, ip, prof));
                    }
                }
            }
            if let Some((a, ip, p)) = chosen {
                return (Some(a), Some(ip), Some(p));
            }
        }
        (None, None, None)
    }
    #[cfg(not(windows))]
    {
        (None, None, None)
    }
}

fn detect_wifi_link() -> (Option<String>, Option<String>) {
    #[cfg(windows)]
    {
        let out = Command::new("netsh")
            .args(["wlan", "show", "interfaces"])
            .output();
        let Ok(o) = out else {
            return (None, None);
        };
        let text = String::from_utf8_lossy(&o.stdout);
        let mut band = None;
        let mut rate = None;
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("Band") {
                if let Some(val) = rest.split(':').nth(1) {
                    band = Some(val.trim().to_string());
                }
            } else if let Some(rest) = trimmed.strip_prefix("Receive rate (Mbps)") {
                if let Some(val) = rest.split(':').nth(1) {
                    rate = Some(val.trim().to_string());
                }
            }
        }
        (band, rate)
    }
    #[cfg(not(windows))]
    {
        (None, None)
    }
}

fn detect_firewall_rules() -> (CapabilityStatus, bool) {
    #[cfg(windows)]
    {
        let ps_cmd = "$r = Get-NetFirewallRule -ErrorAction SilentlyContinue | Where-Object { $_.Enabled -eq 'True' -and $_.DisplayName -match 'Sunshine' }; $priv = [bool]($r | Where-Object { $_.Profile -match 'Private' -and $_.Action -eq 'Allow' }); $pub = [bool]($r | Where-Object { $_.Profile -match 'Public' -and $_.Action -eq 'Allow' }); \"$priv|$pub\"";
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", ps_cmd])
            .output();
        if let Ok(o) = out {
            let line = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let parts: Vec<&str> = line.split('|').collect();
            let priv_ok = parts
                .first()
                .is_some_and(|v| v.eq_ignore_ascii_case("True"));
            let pub_warn = parts.get(1).is_some_and(|v| v.eq_ignore_ascii_case("True"));
            return (
                if priv_ok {
                    CapabilityStatus::Available
                } else {
                    CapabilityStatus::Unavailable
                },
                pub_warn,
            );
        }
        (CapabilityStatus::Error, false)
    }
    #[cfg(not(windows))]
    {
        (CapabilityStatus::NotTested, false)
    }
}

fn detect_audio_endpoints(sunshine_exe: Option<&Path>) -> (CapabilityStatus, Vec<String>) {
    #[cfg(windows)]
    {
        if let Some(exe) = sunshine_exe {
            if let Some(dir) = exe.parent() {
                let audio_info = dir.join("tools").join("audio-info.exe");
                if audio_info.is_file() {
                    if let Ok(o) = Command::new(&audio_info).output() {
                        let text = String::from_utf8_lossy(&o.stdout);
                        let mut names = Vec::new();
                        let mut has_vb = false;
                        for line in text.lines() {
                            if let Some((key, val)) = line.split_once(':') {
                                if key.trim().eq_ignore_ascii_case("Device name") {
                                    let name = val.trim().to_string();
                                    if name.contains("CABLE") || name.contains("VB-Audio") {
                                        has_vb = true;
                                    }
                                    if !name.is_empty() && !names.contains(&name) {
                                        names.push(name);
                                    }
                                }
                            }
                        }
                        return (
                            if has_vb {
                                CapabilityStatus::Available
                            } else {
                                CapabilityStatus::Unavailable
                            },
                            names,
                        );
                    }
                }
            }
        }
        (CapabilityStatus::NotTested, Vec::new())
    }
    #[cfg(not(windows))]
    {
        let _ = sunshine_exe;
        (CapabilityStatus::NotTested, Vec::new())
    }
}

fn detect_controller_backend() -> (Option<String>, CapabilityStatus) {
    #[cfg(windows)]
    {
        let out = Command::new("sc").args(["query", "ViGEmBus"]).output();
        if let Ok(o) = out {
            let text = String::from_utf8_lossy(&o.stdout);
            if text.contains("RUNNING") {
                return (
                    Some("ViGEmBus v1.22.0 (EOL Phase 2/3 test-only)".to_string()),
                    CapabilityStatus::Detected,
                );
            }
        }
        (None, CapabilityStatus::Unavailable)
    }
    #[cfg(not(windows))]
    {
        (None, CapabilityStatus::NotTested)
    }
}

fn find_running_image_pids(image_name: &str) -> Vec<u32> {
    #[cfg(windows)]
    {
        let out = Command::new("tasklist")
            .args([
                "/FI",
                &format!("IMAGENAME eq {image_name}"),
                "/FO",
                "CSV",
                "/NH",
            ])
            .output();
        let Ok(output) = out else {
            return Vec::new();
        };
        let text = String::from_utf8_lossy(&output.stdout);
        let mut pids = Vec::new();
        for line in text.lines() {
            let cols: Vec<&str> = line.split("\",\"").collect();
            if cols.len() >= 2 {
                if let Ok(pid) = cols[1].trim_matches('"').parse::<u32>() {
                    pids.push(pid);
                }
            }
        }
        pids
    }
    #[cfg(not(windows))]
    {
        let _ = image_name;
        Vec::new()
    }
}
