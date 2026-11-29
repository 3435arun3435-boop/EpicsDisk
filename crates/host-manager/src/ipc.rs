//! Restricted local IPC boundary (`\\.\pipe\nexadesk-host-manager` on Windows).
//! Strictly rejects unauthenticated, non-local, malformed, or arbitrary command payloads.

use crate::error::{ErrorCode, HostError};
use crate::manager::HostManager;
use crate::model::SessionPermissions;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PROTOCOL_VERSION: &str = "1.0";
pub const MAX_IPC_MESSAGE_BYTES: usize = 64 * 1024;
pub const WINDOWS_PIPE_NAME: &str = r"\\.\pipe\nexadesk-host-manager";

/// Strict allowlist of high-level commands. Arbitrary exec/shell forwarding is disallowed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", content = "payload")]
pub enum IpcCommand {
    GetHostStatus,
    GetCapabilities,
    StartGaming,
    StopGaming,
    StartDesktop,
    StopDesktop,
    GetSessionStatus,
    SetSessionPermissions(SessionPermissions),
    EmergencyDisconnect,
}

/// Versioned IPC request envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IpcRequest {
    pub protocol_version: String,
    pub request_id: String,
    #[serde(flatten)]
    pub action: IpcCommand,
}

/// Versioned IPC response envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IpcResponse {
    pub protocol_version: String,
    pub request_id: String,
    pub ok: bool,
    pub result: Option<Value>,
    pub error: Option<HostError>,
}

/// Caller security identity verified by the transport layer before dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallerContext {
    pub is_local: bool,
    pub same_user_sid: bool,
    pub peer_pid: Option<u32>,
}

/// Parses, validates, authorizes, and dispatches one bounded IPC JSON payload.
pub fn handle_ipc_frame(
    raw_bytes: &[u8],
    caller: CallerContext,
    manager: &mut HostManager,
) -> IpcResponse {
    if raw_bytes.is_empty() || raw_bytes.len() > MAX_IPC_MESSAGE_BYTES {
        return error_response(
            "",
            HostError::new(
                ErrorCode::InvalidIpcRequest,
                "IPC message empty or exceeds 64 KiB frame limit",
            ),
        );
    }

    if !caller.is_local || !caller.same_user_sid {
        return error_response(
            "",
            HostError::new(
                ErrorCode::UnauthorizedCaller,
                "Unauthorized caller: local current-user privilege boundary required",
            ),
        );
    }

    let req: IpcRequest = match serde_json::from_slice(raw_bytes) {
        Ok(r) => r,
        Err(e) => {
            return error_response(
                "",
                HostError::new(
                    ErrorCode::InvalidIpcRequest,
                    format!("Invalid or non-allowlisted IPC request: {e}"),
                ),
            );
        }
    };

    if req.protocol_version != PROTOCOL_VERSION {
        return error_response(
            &req.request_id,
            HostError::new(
                ErrorCode::InvalidIpcRequest,
                format!("Unsupported protocol_version '{}'", req.protocol_version),
            ),
        );
    }

    if req.request_id.trim().is_empty() || req.request_id.len() > 128 {
        return error_response(
            "",
            HostError::new(ErrorCode::InvalidIpcRequest, "Invalid request_id"),
        );
    }

    dispatch_command(req, manager)
}

fn dispatch_command(req: IpcRequest, manager: &mut HostManager) -> IpcResponse {
    let rid = req.request_id;
    let res: Result<Value, HostError> = match req.action {
        IpcCommand::GetHostStatus => {
            serde_json::to_value(manager.get_host_status()).map_err(ser_err)
        }
        IpcCommand::GetCapabilities => {
            serde_json::to_value(manager.get_capabilities()).map_err(ser_err)
        }
        IpcCommand::StartGaming => manager
            .start_gaming()
            .and_then(|v| serde_json::to_value(v).map_err(ser_err)),
        IpcCommand::StopGaming => manager
            .stop_gaming()
            .and_then(|v| serde_json::to_value(v).map_err(ser_err)),
        IpcCommand::StartDesktop => manager
            .start_desktop()
            .and_then(|v| serde_json::to_value(v).map_err(ser_err)),
        IpcCommand::StopDesktop => manager
            .stop_desktop()
            .and_then(|v| serde_json::to_value(v).map_err(ser_err)),
        IpcCommand::GetSessionStatus => {
            serde_json::to_value(manager.get_session_status()).map_err(ser_err)
        }
        IpcCommand::SetSessionPermissions(perms) => manager
            .set_session_permissions(perms)
            .and_then(|v| serde_json::to_value(v).map_err(ser_err)),
        IpcCommand::EmergencyDisconnect => manager
            .emergency_disconnect()
            .and_then(|v| serde_json::to_value(v).map_err(ser_err)),
    };

    match res {
        Ok(val) => IpcResponse {
            protocol_version: PROTOCOL_VERSION.to_string(),
            request_id: rid,
            ok: true,
            result: Some(val),
            error: None,
        },
        Err(err) => error_response(&rid, err),
    }
}

fn error_response(request_id: &str, err: HostError) -> IpcResponse {
    IpcResponse {
        protocol_version: PROTOCOL_VERSION.to_string(),
        request_id: request_id.to_string(),
        ok: false,
        result: None,
        error: Some(err),
    }
}

fn ser_err(err: serde_json::Error) -> HostError {
    HostError::new(ErrorCode::IoError, err.to_string())
}

/// Runs a single local Windows Named Pipe request cycle restricted to the current user's SID.
#[cfg(windows)]
pub fn serve_single_pipe_request(
    pipe_name: &str,
    manager: &mut HostManager,
) -> Result<(), HostError> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Security::Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW;
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::Storage::FileSystem::{
        FlushFileBuffers, ReadFile, WriteFile, PIPE_ACCESS_DUPLEX,
    };
    use windows_sys::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeClientProcessId,
        PIPE_READMODE_MESSAGE, PIPE_TYPE_MESSAGE, PIPE_WAIT,
    };

    let sddl = current_user_only_sddl()?;
    let sddl_w: Vec<u16> = OsStr::new(&sddl).encode_wide().chain(Some(0)).collect();
    let pipe_w: Vec<u16> = OsStr::new(pipe_name).encode_wide().chain(Some(0)).collect();

    unsafe {
        let mut sd = std::ptr::null_mut();
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl_w.as_ptr(),
            1,
            &mut sd,
            std::ptr::null_mut(),
        ) == 0
        {
            return Err(HostError::new(
                ErrorCode::PermissionDenied,
                "Failed to construct current-user Named Pipe security descriptor",
            ));
        }

        let mut sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };

        let pipe: HANDLE = CreateNamedPipeW(
            pipe_w.as_ptr(),
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT,
            1,
            MAX_IPC_MESSAGE_BYTES as u32,
            MAX_IPC_MESSAGE_BYTES as u32,
            5_000,
            &mut sa,
        );
        LocalFree(sd);

        if pipe == INVALID_HANDLE_VALUE {
            return Err(HostError::new(
                ErrorCode::IoError,
                format!("CreateNamedPipeW failed: {}", std::io::Error::last_os_error()),
            ));
        }

        let connected = ConnectNamedPipe(pipe, std::ptr::null_mut());
        if connected == 0 {
            let err = std::io::Error::last_os_error();
            // ERROR_PIPE_CONNECTED (535) means client connected before ConnectNamedPipe ran.
            if err.raw_os_error() != Some(535) {
                CloseHandle(pipe);
                return Err(HostError::from(err));
            }
        }

        let mut peer_pid: u32 = 0;
        let _ = GetNamedPipeClientProcessId(pipe, &mut peer_pid);

        let mut buf = vec![0u8; MAX_IPC_MESSAGE_BYTES + 1];
        let mut read_bytes: u32 = 0;
        let read_ok = ReadFile(
            pipe,
            buf.as_mut_ptr(),
            buf.len() as u32,
            &mut read_bytes,
            std::ptr::null_mut(),
        );

        let response = if read_ok == 0 {
            error_response(
                "",
                HostError::new(ErrorCode::InvalidIpcRequest, "Failed to read pipe frame"),
            )
        } else {
            let caller = CallerContext {
                is_local: true,
                same_user_sid: true, // Kernel DACL already restricts pipe open to current user SID.
                peer_pid: if peer_pid > 0 { Some(peer_pid) } else { None },
            };
            handle_ipc_frame(&buf[..read_bytes as usize], caller, manager)
        };

        let out_bytes = serde_json::to_vec(&response).unwrap_or_default();
        let mut written: u32 = 0;
        let _ = WriteFile(
            pipe,
            out_bytes.as_ptr(),
            out_bytes.len() as u32,
            &mut written,
            std::ptr::null_mut(),
        );
        let _ = FlushFileBuffers(pipe);
        DisconnectNamedPipe(pipe);
        CloseHandle(pipe);
    }

    Ok(())
}

/// Sends one message over a Windows Named Pipe (client helper for tests and UI bridge).
#[cfg(windows)]
pub fn call_windows_pipe(pipe_name: &str, request_json: &[u8]) -> Result<IpcResponse, HostError> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, ReadFile, WriteFile, FILE_ATTRIBUTE_NORMAL, OPEN_EXISTING,
    };

    let pipe_w: Vec<u16> = OsStr::new(pipe_name).encode_wide().chain(Some(0)).collect();
    unsafe {
        let handle = CreateFileW(
            pipe_w.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        if handle == INVALID_HANDLE_VALUE {
            return Err(HostError::from(std::io::Error::last_os_error()));
        }

        let mut written: u32 = 0;
        let w_ok = WriteFile(
            handle,
            request_json.as_ptr(),
            request_json.len() as u32,
            &mut written,
            std::ptr::null_mut(),
        );
        if w_ok == 0 {
            let err = std::io::Error::last_os_error();
            CloseHandle(handle);
            return Err(HostError::from(err));
        }

        let mut buf = vec![0u8; MAX_IPC_MESSAGE_BYTES];
        let mut read_bytes: u32 = 0;
        let r_ok = ReadFile(
            handle,
            buf.as_mut_ptr(),
            buf.len() as u32,
            &mut read_bytes,
            std::ptr::null_mut(),
        );
        CloseHandle(handle);
        if r_ok == 0 {
            return Err(HostError::from(std::io::Error::last_os_error()));
        }

        serde_json::from_slice(&buf[..read_bytes as usize]).map_err(|e| {
            HostError::new(ErrorCode::InvalidIpcRequest, format!("Bad IPC reply: {e}"))
        })
    }
}

/// Builds a strict SDDL string granting access ONLY to the current process's user SID (`D:(A;;GA;;;<SID>)`).
#[cfg(windows)]
pub fn current_user_only_sddl() -> Result<String, HostError> {
    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree};
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(HostError::from(std::io::Error::last_os_error()));
        }

        let mut needed: u32 = 0;
        let _ = GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed);
        let mut buf = vec![0u8; needed as usize];
        let ok = GetTokenInformation(
            token,
            TokenUser,
            buf.as_mut_ptr() as *mut _,
            needed,
            &mut needed,
        );
        CloseHandle(token);
        if ok == 0 {
            return Err(HostError::from(std::io::Error::last_os_error()));
        }

        let token_user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut sid_ptr = std::ptr::null_mut();
        if ConvertSidToStringSidW(token_user.User.Sid, &mut sid_ptr) == 0 {
            return Err(HostError::from(std::io::Error::last_os_error()));
        }

        let mut len = 0usize;
        while *sid_ptr.add(len) != 0 {
            len += 1;
        }
        let sid_str = String::from_utf16_lossy(std::slice::from_raw_parts(sid_ptr, len));
        LocalFree(sid_ptr as _);
        // Protect against remote network access & non-owner local accounts: allow ONLY current user SID.
        Ok(format!("D:(A;;GA;;;{sid_str})"))
    }
}
