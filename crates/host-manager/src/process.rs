//! Managed process supervision, kernel identity verification, atomic state store, and secret redaction.

use crate::error::{ErrorCode, HostError};
use crate::model::{EngineId, EngineMode, OwnershipKind};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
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
    #[serde(default)]
    pub creation_time_100ns: Option<u64>,
    #[serde(default)]
    pub ownership: OwnershipKind,
    pub allowed_args: Vec<String>,
}

/// Live OS identity snapshot for anti-PID-reuse verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessIdentity {
    pub pid: u32,
    pub executable_path: Option<String>,
    pub creation_time_100ns: Option<u64>,
}

/// Read-only view of the Phase 2 PowerShell One-Click Gaming state file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowershellLauncherState {
    pub managed_pid: Option<u32>,
    pub managed_by: Option<String>,
    pub sunshine_path: Option<String>,
    pub started_at: Option<String>,
}

/// Persisted state file owned exclusively by the Native Rust Host Manager.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedHostState {
    pub schema_version: String,
    pub updated_epoch_secs: u64,
    pub manager_pid: Option<u32>,
    pub records: BTreeMap<String, ManagedProcessRecord>,
}

impl Default for PersistedHostState {
    fn default() -> Self {
        Self {
            schema_version: "nexadesk.native_state.v1".to_string(),
            updated_epoch_secs: 0,
            manager_pid: None,
            records: BTreeMap::new(),
        }
    }
}

/// Atomic file store for `%LOCALAPPDATA%\NexaDesk\native-host-state.json`.
#[derive(Debug, Clone)]
pub struct AtomicStateStore {
    path: PathBuf,
}

impl AtomicStateStore {
    /// Creates an atomic store targeting an explicit state file path.
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Default per-user Windows location isolated from PowerShell's `gaming-host-state.json`.
    pub fn default_path() -> PathBuf {
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            if !local_app_data.trim().is_empty() {
                return PathBuf::from(local_app_data)
                    .join("NexaDesk")
                    .join("native-host-state.json");
            }
        }
        std::env::temp_dir()
            .join("NexaDesk")
            .join("native-host-state.json")
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Loads persisted state safely; returns `(PersistedHostState::default(), Some(warning))` on corruption.
    pub fn load(&self) -> (PersistedHostState, Option<String>) {
        if !self.path.exists() {
            return (PersistedHostState::default(), None);
        }
        match fs::read_to_string(&self.path) {
            Ok(raw) => {
                let cleaned = raw.trim_start_matches('\u{feff}').trim();
                if cleaned.is_empty() {
                    return (
                        PersistedHostState::default(),
                        Some("Native state file was empty; recovered clean state.".to_string()),
                    );
                }
                match serde_json::from_str::<PersistedHostState>(cleaned) {
                    Ok(state) => (state, None),
                    Err(err) => (
                        PersistedHostState::default(),
                        Some(format!(
                            "Corrupt native state JSON detected ({}); recovered clean unmanaged-safe state.",
                            err
                        )),
                    ),
                }
            }
            Err(err) => (
                PersistedHostState::default(),
                Some(format!(
                    "Unable to read native state file ({}); recovered clean state.",
                    err
                )),
            ),
        }
    }

    /// Writes `PersistedHostState` atomically via temp file + `sync_all` + rename.
    pub fn save_atomic(&self, state: &PersistedHostState) -> Result<(), HostError> {
        let mut to_write = state.clone();
        to_write.updated_epoch_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        save_json_atomic(&self.path, &to_write)
    }
}

/// Loads JSON from `path` cleanly or returns `Default` plus a diagnostic warning on read/parse failure.
pub fn load_json_or_default<T: DeserializeOwned + Default>(path: &Path) -> (T, Option<String>) {
    if !path.exists() {
        return (T::default(), None);
    }
    match fs::read_to_string(path) {
        Ok(raw) => {
            let cleaned = raw.trim().trim_start_matches('\u{feff}');
            if cleaned.is_empty() {
                return (
                    T::default(),
                    Some(format!(
                        "State file {} was empty; recovered defaults.",
                        redact_home_path(path)
                    )),
                );
            }
            match serde_json::from_str::<T>(cleaned) {
                Ok(parsed) => (parsed, None),
                Err(err) => (
                    T::default(),
                    Some(format!(
                        "Corrupt JSON in {} ({}); recovered clean state.",
                        redact_home_path(path),
                        err
                    )),
                ),
            }
        }
        Err(err) => (
            T::default(),
            Some(format!(
                "Unable to read {} ({}); recovered defaults.",
                redact_home_path(path),
                err
            )),
        ),
    }
}

/// Atomically writes `value` as pretty JSON via temp file + `sync_all` + rename.
pub fn save_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), HostError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let payload = serde_json::to_string_pretty(value)
        .map_err(|e| HostError::new(ErrorCode::IoError, e.to_string()))?;

    let tmp_name = format!(
        "{}.tmp.{}",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("nexadesk-state.json"),
        std::process::id()
    );
    let tmp_path = path.with_file_name(tmp_name);

    {
        let mut file = File::create(&tmp_path)?;
        file.write_all(payload.as_bytes())?;
        file.write_all(b"\n")?;
        file.sync_all()?;
    }

    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(HostError::from(err));
    }
    Ok(())
}

/// Strictly read-only inspection of PowerShell One-Click `gaming-host-state.json`.
pub fn read_powershell_launcher_state() -> Option<PowershellLauncherState> {
    let local_app_data = std::env::var("LOCALAPPDATA").ok()?;
    if local_app_data.trim().is_empty() {
        return None;
    }
    let ps_state_path = PathBuf::from(local_app_data)
        .join("NexaDesk")
        .join("gaming-host-state.json");
    let raw = fs::read_to_string(ps_state_path).ok()?;
    let cleaned = raw.trim_start_matches('\u{feff}').trim();
    serde_json::from_str::<PowershellLauncherState>(cleaned).ok()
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

    /// Queries executable path and kernel creation time for anti-PID-reuse verification.
    fn query_process_identity(&self, pid: u32) -> Option<ProcessIdentity>;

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
                format!("Failed to launch {}: {}", redact_home_path(exe_path), e),
            )
        })?;

        let pid = child.id();
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let identity = self.query_process_identity(pid);
        let canonical_exe = identity
            .as_ref()
            .and_then(|id| id.executable_path.clone())
            .unwrap_or_else(|| exe_path.to_string_lossy().into_owned());
        let creation_time_100ns = identity.and_then(|id| id.creation_time_100ns);

        // Intentionally drop `Child` handle without waiting so engine stays alive independently.
        Ok(ManagedProcessRecord {
            engine_id: EngineId::Sunshine,
            mode: EngineMode::Gaming,
            pid,
            executable_path: canonical_exe,
            start_time_epoch_secs: now_secs,
            creation_time_100ns,
            ownership: OwnershipKind::ManagedByNative,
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
        let image_name = format!("{}.exe", exe_stem.trim_end_matches(".exe"));
        find_running_image_pids(&image_name)
    }

    fn query_process_identity(&self, pid: u32) -> Option<ProcessIdentity> {
        #[cfg(windows)]
        {
            if !is_windows_pid_alive(pid) {
                return None;
            }
            Some(ProcessIdentity {
                pid,
                executable_path: query_windows_process_path(pid),
                creation_time_100ns: query_windows_process_creation_time(pid),
            })
        }
        #[cfg(not(windows))]
        {
            let _ = pid;
            None
        }
    }

    fn terminate_owned(&self, record: &ManagedProcessRecord) -> Result<(), HostError> {
        if record.ownership != OwnershipKind::ManagedByNative {
            return Err(HostError::new(
                ErrorCode::UnmanagedProcessProtected,
                format!(
                    "PID {} ownership {:?} is unmanaged by Native Host Manager; termination refused.",
                    record.pid, record.ownership
                ),
            ));
        }

        if !self.is_pid_alive(record.pid) {
            return Ok(());
        }

        #[cfg(windows)]
        {
            let live_identity = self.query_process_identity(record.pid);
            verify_record_identity(record, live_identity.as_ref())?;

            let status = Command::new("taskkill")
                .args(["/PID", &record.pid.to_string(), "/F"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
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

/// Verifies a live process still matches the recorded executable path and kernel creation time.
pub fn verify_record_identity(
    record: &ManagedProcessRecord,
    live_identity: Option<&ProcessIdentity>,
) -> Result<(), HostError> {
    if record.ownership != OwnershipKind::ManagedByNative {
        return Err(HostError::new(
            ErrorCode::UnmanagedProcessProtected,
            format!(
                "PID {} is marked {:?}; refusing termination.",
                record.pid, record.ownership
            ),
        ));
    }

    let Some(live) = live_identity else {
        return Ok(());
    };

    if let Some(actual_path) = &live.executable_path {
        if !normalized_exe_match(&record.executable_path, actual_path) {
            return Err(HostError::new(
                ErrorCode::UnmanagedProcessProtected,
                format!(
                    "PID {} executable mismatch; refusing to terminate unmanaged/reused process.",
                    record.pid
                ),
            ));
        }
    }

    if let (Some(expected_ctime), Some(actual_ctime)) =
        (record.creation_time_100ns, live.creation_time_100ns)
    {
        if expected_ctime != actual_ctime {
            return Err(HostError::new(
                ErrorCode::UnmanagedProcessProtected,
                format!(
                    "PID {} creation time mismatch ({} != {}); refusing termination of reused PID.",
                    record.pid, expected_ctime, actual_ctime
                ),
            ));
        }
    }

    Ok(())
}

fn normalized_exe_match(expected: &str, actual: &str) -> bool {
    let exp_norm = expected.replace('/', "\\").to_ascii_lowercase();
    let act_norm = actual.replace('/', "\\").to_ascii_lowercase();
    if exp_norm == act_norm {
        return true;
    }
    let exp_name = Path::new(&exp_norm)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let act_name = Path::new(&act_norm)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    !exp_name.is_empty() && exp_name == act_name && !exp_norm.contains('\\')
}

/// Ownership registry ensuring NexaDesk never terminates unmanaged manual processes.
#[derive(Debug, Default)]
pub struct OwnershipRegistry {
    managed: BTreeMap<String, ManagedProcessRecord>,
    store: Option<AtomicStateStore>,
    load_warnings: Vec<String>,
}

impl OwnershipRegistry {
    /// Creates an in-memory registry (used in pure unit tests).
    pub fn in_memory() -> Self {
        Self::default()
    }

    /// Loads persisted state from `AtomicStateStore` and validates live PID identities.
    pub fn load_with_store(store: AtomicStateStore, process_ctl: &dyn ProcessController) -> Self {
        let (state, warning) = store.load();
        let mut load_warnings = Vec::new();
        if let Some(warn) = warning {
            load_warnings.push(warn);
        }

        let mut retained = BTreeMap::new();
        let mut changed = false;
        for (key, rec) in state.records {
            if !process_ctl.is_pid_alive(rec.pid) {
                changed = true;
                load_warnings.push(format!(
                    "Cleared stale {} PID {} (process no longer alive).",
                    key, rec.pid
                ));
                continue;
            }
            let identity = process_ctl.query_process_identity(rec.pid);
            if verify_record_identity(&rec, identity.as_ref()).is_err() {
                changed = true;
                load_warnings.push(format!(
                    "Dropped {} PID {} after identity/creation-time mismatch (anti-PID-reuse protection).",
                    key, rec.pid
                ));
                continue;
            }
            retained.insert(key, rec);
        }

        let registry = Self {
            managed: retained,
            store: Some(store),
            load_warnings,
        };
        if changed {
            let _ = registry.persist();
        }
        registry
    }

    pub fn take_load_warnings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.load_warnings)
    }

    /// Registers a process started by NexaDesk and persists atomically if backed by a store.
    pub fn register(&mut self, key: &str, record: ManagedProcessRecord) {
        self.managed.insert(key.to_string(), record);
        let _ = self.persist();
    }

    /// Removes a managed process record once stopped and persists atomically if backed by a store.
    pub fn remove(&mut self, key: &str) -> Option<ManagedProcessRecord> {
        let removed = self.managed.remove(key);
        if removed.is_some() {
            let _ = self.persist();
        }
        removed
    }

    /// Retrieves a managed process record if present.
    pub fn get(&self, key: &str) -> Option<&ManagedProcessRecord> {
        self.managed.get(key)
    }

    /// Checks whether an active PID belongs to NexaDesk or is an unmanaged third-party/manual app.
    pub fn is_managed_pid(&self, key: &str, pid: u32) -> bool {
        self.managed
            .get(key)
            .is_some_and(|rec| rec.pid == pid && rec.ownership == OwnershipKind::ManagedByNative)
    }

    pub fn persist(&self) -> Result<(), HostError> {
        let Some(store) = &self.store else {
            return Ok(());
        };
        let state = PersistedHostState {
            schema_version: "nexadesk.native_state.v1".to_string(),
            updated_epoch_secs: 0,
            manager_pid: Some(std::process::id()),
            records: self.managed.clone(),
        };
        store.save_atomic(&state)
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

pub(crate) fn find_running_image_pids(image_name: &str) -> Vec<u32> {
    #[cfg(windows)]
    {
        // Uses built-in tasklist CSV (fixed args, no shell interpolation).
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

#[cfg(windows)]
fn query_windows_process_creation_time(pid: u32) -> Option<u64> {
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME};
    use windows_sys::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut creation = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let mut exit = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let mut kernel = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let mut user = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let ok = GetProcessTimes(handle, &mut creation, &mut exit, &mut kernel, &mut user);
        CloseHandle(handle);
        if ok == 0 {
            return None;
        }
        let val = ((creation.dwHighDateTime as u64) << 32) | (creation.dwLowDateTime as u64);
        Some(val)
    }
}
