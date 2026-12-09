//! Real local Control Plane TLS end-to-end integration tests for `DesktopControlPlaneBridge`.
//! Boots an authentic `nexadesk-control-plane` HTTPS/TLS server backed by SQLite + rcgen cert,
//! and exercises pairing, permissions, session lifecycle, revocation, pin mismatch, auth rejection,
//! offline error handling, and recovery with secret-redaction checks.

use nexadesk_client_core::sha256_hex;
use nexadesk_control_plane::config::{ControlPlaneConfig, TlsConfig};
use nexadesk_control_plane::routes::ControlPlaneState;
use nexadesk_control_plane::server::{spawn_control_plane_server, RunningServerHandle};
use nexadesk_desktop_lib::control_plane_client::{
    ControlPlaneConfigInput, DesktopConfirmPairingInput, DesktopControlPlaneBridge,
    UpdateDevicePermissionsInput,
};
use std::path::PathBuf;
use std::sync::Arc;

fn test_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nexadesk_desktop_cp_{name}_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

struct LiveControlPlaneFixture {
    dir: PathBuf,
    cert_fp: String,
    cert_path: PathBuf,
    key_path: PathBuf,
    admin_secret: String,
    handle: Option<RunningServerHandle>,
}

impl LiveControlPlaneFixture {
    async fn start(name: &str) -> Self {
        let dir = test_temp_dir(name);
        let cert = rcgen::generate_simple_self_signed(vec![
            "127.0.0.1".to_string(),
            "localhost".to_string(),
        ])
        .expect("generate self-signed cert");
        let cert_pem = cert.cert.pem();
        let key_pem = cert.key_pair.serialize_pem();
        let cert_fp = sha256_hex(cert.cert.der().as_ref());

        let cert_path = dir.join("cp.crt.pem");
        let key_path = dir.join("cp.key.pem");
        std::fs::write(&cert_path, cert_pem).unwrap();
        std::fs::write(&key_path, key_pem).unwrap();

        let admin_secret = "desktop-integration-admin-secret-998877".to_string();
        let mut cfg = ControlPlaneConfig::for_testing(
            dir.join("cp.sqlite"),
            dir.join("staging"),
            &admin_secret,
        );
        cfg.host_fingerprint_sha256 = cert_fp.clone();
        cfg.tls = Some(TlsConfig {
            cert_pem_path: cert_path.clone(),
            key_pem_path: key_path.clone(),
        });

        let state = Arc::new(ControlPlaneState::initialize(cfg).expect("init state"));
        let handle = spawn_control_plane_server(state)
            .await
            .expect("spawn TLS control plane server");

        Self {
            dir,
            cert_fp,
            cert_path,
            key_path,
            admin_secret,
            handle: Some(handle),
        }
    }

    fn addr_str(&self) -> String {
        self.handle
            .as_ref()
            .expect("server running")
            .local_addr
            .to_string()
    }

    async fn restart_same_db(&mut self) -> String {
        let mut cfg = ControlPlaneConfig::for_testing(
            self.dir.join("cp.sqlite"),
            self.dir.join("staging"),
            &self.admin_secret,
        );
        cfg.host_fingerprint_sha256 = self.cert_fp.clone();
        cfg.tls = Some(TlsConfig {
            cert_pem_path: self.cert_path.clone(),
            key_pem_path: self.key_path.clone(),
        });
        let state = Arc::new(ControlPlaneState::initialize(cfg).expect("reinit state"));
        let handle = spawn_control_plane_server(state)
            .await
            .expect("respawn TLS server");
        let addr = handle.local_addr.to_string();
        self.handle = Some(handle);
        addr
    }
}

impl Drop for LiveControlPlaneFixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[tokio::test]
async fn desktop_bridge_end_to_end_pinned_tls_pairing_sessions_permissions_revocation_and_recovery()
{
    let mut fixture = LiveControlPlaneFixture::start("e2e").await;
    let bridge = DesktopControlPlaneBridge::new();

    // 1. Unconfigured & invalid inputs fail cleanly
    let err_unconf = bridge
        .check_health()
        .await
        .expect_err("must require config");
    assert_eq!(err_unconf.code, "not_configured");
    let err_bad_fp = bridge
        .configure(ControlPlaneConfigInput {
            server_addr: fixture.addr_str(),
            expected_cert_sha256: "short".to_string(),
            admin_token: None,
            timeout_ms: None,
            max_retries: None,
        })
        .expect_err("invalid fp rejected");
    assert_eq!(err_bad_fp.code, "bad_request");

    // 2. Wrong SHA-256 fingerprint pin rejects connection over real TLS
    bridge
        .configure(ControlPlaneConfigInput {
            server_addr: fixture.addr_str(),
            expected_cert_sha256: "f".repeat(64),
            admin_token: Some(fixture.admin_secret.clone()),
            timeout_ms: Some(1_500),
            max_retries: Some(1),
        })
        .unwrap();
    let pin_err = bridge
        .check_health()
        .await
        .expect_err("wrong cert pin must fail");
    assert_eq!(pin_err.code, "certificate_pin_error");
    assert_eq!(bridge.status_snapshot().connection_state, "FAILED");

    // 3. Valid pin succeeds against /healthz and /api/v1/capabilities
    let cfg_ok = bridge
        .configure(ControlPlaneConfigInput {
            server_addr: fixture.addr_str(),
            expected_cert_sha256: fixture.cert_fp.clone(),
            admin_token: Some(fixture.admin_secret.clone()),
            timeout_ms: Some(10_000),
            max_retries: Some(2),
        })
        .unwrap();
    assert!(cfg_ok.configured);
    assert!(cfg_ok.has_admin_token);
    let snap = bridge.check_health().await.expect("pinned TLS healthz");
    assert_eq!(snap.connection_state, "CONNECTED");
    assert!(snap.tls_configured);
    assert!(snap.streaming_engine_control_only);
    assert!(!snap.public_wan_relay_active);

    // 4. Wrong admin token returns unauthorized without exposing token in error text
    let bad_admin = "wrong-secret-abc-99999";
    let unauth_err = bridge
        .create_pairing_challenge(Some(bad_admin.to_string()), None)
        .await
        .expect_err("invalid admin rejected");
    assert_eq!(unauth_err.code, "unauthorized");
    assert!(!unauth_err.message.contains(bad_admin));

    // 5. Pairing cancel flow
    let canceled_ch = bridge
        .create_pairing_challenge(None, Some(60))
        .await
        .expect("create challenge");
    assert!(bridge
        .cancel_pairing_challenge(None, &canceled_ch.challenge_id)
        .await
        .expect("cancel pairing"));

    // 6. Invalid pairing PIN rejected, then valid PIN succeeds and registers device + session
    let challenge = bridge
        .create_pairing_challenge(None, Some(120))
        .await
        .expect("create active challenge");
    let bad_pin = "000000";
    let pin_reject = bridge
        .confirm_pairing(DesktopConfirmPairingInput {
            pairing_uri: Some(challenge.pairing_uri.clone()),
            challenge_id: None,
            nonce_hex: None,
            host_id: None,
            host_fingerprint_sha256: None,
            expires_at_secs: None,
            pairing_pin: bad_pin.to_string(),
            device_id: "desktop-win11-01".to_string(),
            device_name: "Arun-Desk-UI".to_string(),
            device_type: Some("desktop".to_string()),
            engine_mode: Some("gaming".to_string()),
        })
        .await
        .expect_err("bad pairing pin rejected");
    assert_eq!(pin_reject.code, "unauthorized");

    let paired = bridge
        .confirm_pairing(DesktopConfirmPairingInput {
            pairing_uri: Some(challenge.pairing_uri),
            challenge_id: None,
            nonce_hex: None,
            host_id: None,
            host_fingerprint_sha256: None,
            expires_at_secs: None,
            pairing_pin: challenge.pairing_pin,
            device_id: "desktop-win11-01".to_string(),
            device_name: "Arun-Desk-UI".to_string(),
            device_type: Some("desktop".to_string()),
            engine_mode: Some("gaming".to_string()),
        })
        .await
        .expect("confirm valid pairing");
    assert!(paired.has_session_token);
    assert!(bridge.has_stored_session_token());
    assert_eq!(paired.device.device_id, "desktop-win11-01");
    assert_eq!(paired.session.engine_mode, "gaming");

    // 7. Device listing, current session query, and permission updates + path traversal guard
    let devices = bridge.list_devices(None).await.expect("list devices");
    assert_eq!(devices.len(), 1);
    let curr = bridge.get_current_session().await.expect("current session");
    assert_eq!(curr.session.session_id, paired.session.session_id);

    let traversal_err = bridge
        .update_device_permissions(UpdateDevicePermissionsInput {
            admin_token: None,
            device_id: "desktop-win11-01".to_string(),
            files: true,
            clipboard: true,
            gamepad: true,
            system_actions: false,
            allowed_folders: vec!["D:\\NexaDesk\\..\\Secrets".to_string()],
        })
        .await
        .expect_err("path traversal allowed_folder rejected");
    assert_eq!(traversal_err.code, "bad_request");

    let allowed_folder = fixture.dir.to_string_lossy().to_string();
    let updated_dev = bridge
        .update_device_permissions(UpdateDevicePermissionsInput {
            admin_token: None,
            device_id: "desktop-win11-01".to_string(),
            files: true,
            clipboard: true,
            gamepad: true,
            system_actions: true,
            allowed_folders: vec![allowed_folder.clone()],
        })
        .await
        .expect("update device permissions");
    assert!(updated_dev.permissions.files);
    assert!(updated_dev.permissions.clipboard);
    assert!(updated_dev.permissions.gamepad);
    assert!(updated_dev.permissions.system_actions);
    assert_eq!(updated_dev.allowed_folders, vec![allowed_folder]);

    // 9. WAN Remote Access disabled by default; owner opt-in over admin auth enables authorized WAN status
    let wan_initial = bridge
        .get_wan_status()
        .await
        .expect("query initial wan status");
    assert!(!wan_initial.remote_access_enabled);
    assert!(!wan_initial.authorized_for_wan);
    assert!(wan_initial.diagnostics.sunshine_web_ui_locked_localhost);

    let wan_enabled = bridge
        .update_wan_config(None, true, None, Some(5_000))
        .await
        .expect("enable wan remote access");
    assert!(wan_enabled.remote_access_enabled);
    assert_eq!(wan_enabled.max_mobile_bitrate_kbps, 5_000);

    let wan_after = bridge
        .get_wan_status()
        .await
        .expect("query enabled wan status");
    assert!(wan_after.remote_access_enabled);
    assert!(wan_after.authorized_for_wan);

    // Authorize WAN session with overlay IP & peer public key, then disconnect cleanly
    let wan_auth = bridge
        .authorize_wan_session(
            "100.88.10.10".to_string(),
            Some(nexadesk_host_manager::wan::WanProfilePreset::HighQuality),
            Some("nodekey:0123456789abcdef0123456789abcdef".to_string()),
        )
        .await
        .expect("authorize wan session over TLS");
    assert!(wan_auth.authorized);
    assert!(wan_auth.peer_identity_verified);
    assert_eq!(wan_auth.desktop_target_app, "Desktop");

    let wan_disc = bridge
        .disconnect_wan_session(None)
        .await
        .expect("disconnect wan session");
    assert!(wan_disc.active_wan_session_id.is_none());

    // Disable cleanly before disconnect/revoke checks
    let _ = bridge
        .update_wan_config(None, false, None, None)
        .await
        .unwrap();

    // Reconnect rotates token and disconnect invalidates session cleanly
    let reconnected = bridge
        .reconnect_session(None, &paired.session.session_id, "desktop-win11-01")
        .await
        .expect("reconnect session");
    assert_eq!(reconnected.session_id, paired.session.session_id);
    assert!(bridge.get_current_session().await.is_ok());

    assert!(bridge
        .disconnect_session(None)
        .await
        .expect("disconnect active session"));
    assert!(!bridge.has_stored_session_token());
    assert_eq!(
        bridge
            .get_current_session()
            .await
            .expect_err("disconnected session fails")
            .code,
        "unauthorized"
    );

    // 9. Audit log contains real events & Device revocation locks out re-use
    let audits = bridge.list_audit_events(None).await.expect("audit log");
    assert!(audits.iter().any(|a| a.event_type == "pairing_confirm"));
    assert!(audits.iter().any(|a| a.event_type == "session_reconnected"));

    assert!(bridge
        .revoke_device(None, "desktop-win11-01")
        .await
        .expect("revoke device"));
    let devs_after = bridge.list_devices(None).await.expect("list after revoke");
    assert!(devs_after[0].revoked);

    // 10. Server offline -> clean network error, then recovery when server restarts
    if let Some(handle) = fixture.handle.take() {
        handle.shutdown().await;
    }
    let offline_err = bridge
        .check_health()
        .await
        .expect_err("offline server fails");
    assert_eq!(offline_err.code, "network_error");
    assert_eq!(bridge.status_snapshot().connection_state, "FAILED");

    let new_addr = fixture.restart_same_db().await;
    bridge
        .configure(ControlPlaneConfigInput {
            server_addr: new_addr,
            expected_cert_sha256: fixture.cert_fp.clone(),
            admin_token: Some(fixture.admin_secret.clone()),
            timeout_ms: Some(2_500),
            max_retries: Some(2),
        })
        .unwrap();
    let recovered = bridge
        .check_health()
        .await
        .expect("recovered after restart");
    assert_eq!(recovered.connection_state, "CONNECTED");
}
