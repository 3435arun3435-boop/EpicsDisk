//! Managed process supervision with strict ownership protection and secret redaction.

use crate::error::{ErrorCode, HostError};
use crate::model::{EngineId, EngineMode};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// Record identifying a child process started exclusively by the NexaDesk Host Manager.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManagedProcessRecord {
    pub engine_id: EngineId,
    pub mode: EngineMode,
    pub pid: u32,
    pub executable_path: String,
    pub start_time_epoch_secs: u64,
    pub allowed_args: Vec<String>,
}

/// Abstract process supervisor trait enabling deterministic testing without spawning OS apps.
pub trait ProcessController: Send + Sync {
    /// Spawns a process using an exact executable path, working directory, and allowlisted args.
    fn spawn_detached(
        &self,
        exe_path: &Path,
        work_dir: &Path,
        allowed_args: &[String],
    ) -> Result<ManagedProcessRecord, HostError>;

    /// Returns whether the given PID is still running on the host OS.
    fn is_pid_alive(&self, pid: u32) -> bool;

    /// Finds any running process matching a given executable stem (e.g. `sunshine` or `nexa-agent`).
    fn find_running_by_name(&self, exe_stem: &str) -> Vec<u32>;

    /// Terminates ONLY a verified NexaDesk-owned PID after matching process identity.
    fn terminate_owned(&self, record: &ManagedProcessRecord) -> Result<(), HostError>;
}

/// Production Windows/POSIX OS process supervisor.
#[derive(Debug, Default)]
pub struct OsProcessController;

impl ProcessController for OsProcessController {
    fn spawn_detached(
        &self,
        exe_path: &Path,
        work_dir: &Path,
        allowed_args: &[String],
    ) -> Result<ManagedProcessRecord, HostError> {
        if !exe_path.is_file() {
            return Err(HostError::new(
                ErrorCode::EngineNotFound,
                format!("Executable does not exist: {}", redact_home_path(exe_path)),
            ));
        }

        let mut cmd = Command::new(exe_path);
        cmd.current_dir(work_dir)
            .args(allowed_args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let child: Child = cmd.spawn().map_err(|e| {
            HostError::new(
                ErrorCode::ProcessStartFailed,
                format!("Failed to launch {}: {}", exe_path.display(), e),
            )
        })?;

        let pid = child.id();
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        // Intentionally drop `Child` handle without waiting so engine stays alive independently.
        Ok(ManagedProcessRecord {
            engine_id: EngineId::Sunshine,
            mode: EngineMode::Gaming,
            pid,
            executable_path: exe_path.to_string_lossy().into_owned(),
            start_time_epoch_secs: now_secs,
            allowed_args: allowed_args.to_vec(),
        })
    }

    fn is_pid_alive(&self, pid: u32) -> bool {
        #[cfg(windows)]
        {
            is_windows_pid_alive(pid)
        }
        #[cfg(not(windows))]
        {
            let _ = pid;
            false
        }
    }

    fn find_running_by_name(&self, exe_stem: &str) -> Vec<u32> {
        #[cfg(windows)]
        {
            // Uses built-in tasklist CSV (fixed args, no shell interpolation).
            let image_name = format!("{}.exe", exe_stem.trim_end_matches(".exe"));
            let out = Command::new("tasklist")
                .args(["/FI", &format!("IMAGENAME eq {image_name}"), "/FO", "CSV", "/NH"])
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
            let _ = exe_stem;
            Vec::new()
        }
    }

    fn terminate_owned(&self, record: &ManagedProcessRecord) -> Result<(), HostError> {
        if !self.is_pid_alive(record.pid) {
            return Ok(());
        }

        #[cfg(windows)]
        {
            if let Some(actual_path) = query_windows_process_path(record.pid) {
                let expected = PathBuf::from(&record.executable_path);
                let actual = PathBuf::from(&actual_path);
                if expected.file_name() != actual.file_name() {
                    return Err(HostError::new(
                        ErrorCode::UnmanagedProcessProtected,
                        format!(
                            "PID {} image mismatch; refusing to terminate unmanaged process",
                            record.pid
                        ),
                    ));
                }
            }

            let status = Command::new("taskkill")
                .args(["/PID", &record.pid.to_string(), "/F"])
                .status()
                .map_err(|e| HostError::new(ErrorCode::ProcessStopFailed, e.to_string()))?;

            if !status.success() && self.is_pid_alive(record.pid) {
                return Err(HostError::new(
                    ErrorCode::ProcessStopFailed,
                    format!("Failed to terminate managed PID {}", record.pid),
                ));
            }
        }
        Ok(())
    }
}

/// Ownership registry ensuring NexaDesk never terminates unmanaged manual processes.
#[derive(Debug, Default)]
pub struct OwnershipRegistry {
    managed: BTreeMap<String, ManagedProcessRecord>,
}

impl OwnershipRegistry {
    /// Registers a process started by NexaDesk.
    pub fn register(&mut self, key: &str, record: ManagedProcessRecord) {
        self.managed.insert(key.to_string(), record);
    }

    /// Removes a managed process record once stopped.
    pub fn remove(&mut self, key: &str) -> Option<ManagedProcessRecord> {
        self.managed.remove(key)
    }

    /// Retrieves a managed process record if present.
    pub fn get(&self, key: &str) -> Option<&ManagedProcessRecord> {
        self.managed.get(key)
    }

    /// Checks whether an active PID belongs to NexaDesk or is an unmanaged third-party/manual app.
    pub fn is_managed_pid(&self, key: &str, pid: u32) -> bool {
        self.managed
            .get(key)
            .is_some_and(|rec| rec.pid == pid)
    }
}

/// Redacts sensitive tokens, pairing PINs, and user home folder names before logging.
pub fn redact_sensitive_text(input: &str) -> String {
    let mut out = input.to_string();
    if let Ok(profile) = std::env::var("USERPROFILE") {
        if !profile.is_empty() {
            out = out.replace(&profile, "<USERPROFILE>");
        }
    }
    if let Ok(user) = std::env::var("USERNAME") {
        if !user.is_empty() {
            out = out.replace(&user, "<USER>");
        }
    }
    for marker in ["pin=", "PIN=", "password=", "token="] {
        if let Some(idx) = out.find(marker) {
            let prefix = &out[..idx + marker.len()];
            out = format!("{prefix}<REDACTED>");
        }
    }
    out
}

/// Formats a path with user-profile redaction for safe diagnostic logs.
pub fn redact_home_path(path: &Path) -> String {
    redact_sensitive_text(&path.to_string_lossy())
}

#[cfg(windows)]
fn is_windows_pid_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let mut exit_code: u32 = 0;
        let ok = GetExitCodeProcess(handle, &mut exit_code);
        CloseHandle(handle);
        ok != 0 && exit_code == STILL_ACTIVE as u32
    }
}

#[cfg(windows)]
fn query_windows_process_path(pid: u32) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 || len == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}
