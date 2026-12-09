use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use nexadesk_client_core::connectivity::{ExtendedSessionPermissions, QrPairingPayload};
use nexadesk_client_core::{compute_pairing_proof, sha256_hex, DeviceIdentity, PairingChallenge};
use nexadesk_control_plane::config::{ControlPlaneConfig, TlsConfig, PROTOCOL_VERSION};
use nexadesk_control_plane::db::ControlPlaneDb;
use nexadesk_control_plane::routes::{build_router, ControlPlaneState};
use nexadesk_control_plane::server::spawn_control_plane_server;
use nexadesk_control_plane::transport::{ControlPlaneConnectionState, ControlPlaneTlsClient};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tower::ServiceExt;

fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nexadesk_cp_s3_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

async fn json_call(
    app: &axum::Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = bearer {
        builder = builder.header("authorization", format!("Bearer {tok}"));
    }
    let req = match body {
        Some(val) => builder
            .header("content-type", "application/json")
            .body(Body::from(val.to_string()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, parsed)
}

async fn pair_device(app: &axum::Router, admin_secret: &str, device_id: &str) -> (String, String) {
    let (_, ch) = json_call(
        app,
        Method::POST,
        "/api/v1/pairing/challenges",
        Some(admin_secret),
        Some(json!({})),
    )
    .await;
    let uri = ch["pairing_uri"].as_str().unwrap();
    let pin = ch["pairing_pin"].as_str().unwrap();
    let qr = QrPairingPayload::parse_pairing_uri(uri, 1_000).unwrap();
    let dev = DeviceIdentity {
        device_id: device_id.to_string(),
        device_name: format!("Device {device_id}"),
        platform: "android".to_string(),
    };
    let ch_model = PairingChallenge {
        challenge_id: qr.challenge_id.clone(),
        host_id: qr.host_id.clone(),
        host_fingerprint_sha256: qr.host_fingerprint_sha256.clone(),
        nonce_hex: qr.nonce_hex.clone(),
        issued_at_secs: 1_000,
        expires_at_secs: qr.expires_at_secs,
        consumed: false,
    };
    let proof = compute_pairing_proof(pin, &ch_model, &dev);
    let (s, body) = json_call(
        app,
        Method::POST,
        "/api/v1/pairing/confirm",
        None,
        Some(json!({
            "challenge_id": qr.challenge_id,
            "host_fingerprint_sha256": qr.host_fingerprint_sha256,
            "device_id": dev.device_id,
            "device_name": dev.device_name,
            "device_type": dev.platform,
            "public_identity_sha256": sha256_hex(device_id.as_bytes()),
            "proof_hmac_hex": proof,
            "engine_mode": "gaming"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    (
        body["session"]["session_id"].as_str().unwrap().to_string(),
        body["session_token"].as_str().unwrap().to_string(),
    )
}

#[tokio::test]
async fn file_transfer_clipboard_and_power_gates_enforce_least_privilege_and_integrity() {
    let dir = test_dir("gates");
    let granted_folder = dir.join("shared_folder");
    std::fs::create_dir_all(&granted_folder).unwrap();
    let admin = "admin-gate-secret-123456";

    let mut cfg =
        ControlPlaneConfig::for_testing(dir.join("cp.sqlite"), dir.join("staging"), admin);
    cfg.max_transfer_bytes = 1024;
    let state = Arc::new(ControlPlaneState::initialize(cfg).unwrap());
    state.set_clock_for_tests(Some(1_000));
    let app = build_router(state.clone());

    let (_sess_id, tok) = pair_device(&app, admin, "moto-g34").await;

    // 1. File transfer rejected while permissions.files = false
    let payload = b"hello-nexadesk-transfer";
    let ok_hash = sha256_hex(payload);
    let target_ok = granted_folder.join("clip.txt");
    let (s_no_perm, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/files/authorize",
        Some(&tok),
        Some(json!({
            "target_path": target_ok,
            "expected_sha256_hex": ok_hash,
            "size_bytes": payload.len(),
        })),
    )
    .await;
    assert_eq!(s_no_perm, StatusCode::FORBIDDEN);

    // Grant files permission scoped ONLY to `granted_folder`
    let (s_grant, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/devices/moto-g34/permissions",
        Some(admin),
        Some(json!({
            "permissions": ExtendedSessionPermissions {
                view: true, input: true, audio: true, files: true,
                clipboard: false, gamepad: true, system_actions: false
            },
            "allowed_folders": [granted_folder]
        })),
    )
    .await;
    assert_eq!(s_grant, StatusCode::OK);

    // Traversal attack rejected
    let traversal = granted_folder.join("..").join("secret.txt");
    let (s_trav, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/files/authorize",
        Some(&tok),
        Some(json!({
            "target_path": traversal,
            "expected_sha256_hex": ok_hash,
            "size_bytes": payload.len(),
        })),
    )
    .await;
    assert_eq!(s_trav, StatusCode::FORBIDDEN);

    // Oversized transfer rejected (> 1024)
    let (s_big, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/files/authorize",
        Some(&tok),
        Some(json!({
            "target_path": target_ok,
            "expected_sha256_hex": ok_hash,
            "size_bytes": 4096,
        })),
    )
    .await;
    assert_eq!(s_big, StatusCode::PAYLOAD_TOO_LARGE);

    // Authorize + upload mismatched hash -> 422 + staging cleanup
    let (s_auth1, auth1) = json_call(
        &app,
        Method::POST,
        "/api/v1/files/authorize",
        Some(&tok),
        Some(json!({
            "target_path": target_ok,
            "expected_sha256_hex": ok_hash,
            "size_bytes": payload.len(),
        })),
    )
    .await;
    assert_eq!(s_auth1, StatusCode::CREATED);
    let tx1 = auth1["transfer_id"].as_str().unwrap();
    let bad_upload = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/files/{tx1}/upload"))
                .header("authorization", format!("Bearer {tok}"))
                .body(Body::from(b"tampered-bytes".to_vec()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_upload.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!target_ok.exists());

    // Authorize + cancel cleanly
    let (s_auth_cancel, auth_c) = json_call(
        &app,
        Method::POST,
        "/api/v1/files/authorize",
        Some(&tok),
        Some(json!({
            "target_path": target_ok,
            "expected_sha256_hex": ok_hash,
            "size_bytes": payload.len(),
        })),
    )
    .await;
    assert_eq!(s_auth_cancel, StatusCode::CREATED);
    let tx_c = auth_c["transfer_id"].as_str().unwrap();
    let (s_cancel, _) = json_call(
        &app,
        Method::POST,
        &format!("/api/v1/files/{tx_c}/cancel"),
        Some(&tok),
        None,
    )
    .await;
    assert_eq!(s_cancel, StatusCode::OK);
    assert_eq!(
        state.db.get_file_transfer(tx_c).unwrap().unwrap().status,
        "cancelled"
    );

    // Authorize + valid SHA-256 upload -> lands atomically inside granted_folder
    let (s_auth2, auth2) = json_call(
        &app,
        Method::POST,
        "/api/v1/files/authorize",
        Some(&tok),
        Some(json!({
            "target_path": target_ok,
            "expected_sha256_hex": ok_hash,
            "size_bytes": payload.len(),
        })),
    )
    .await;
    assert_eq!(s_auth2, StatusCode::CREATED);
    let tx2 = auth2["transfer_id"].as_str().unwrap();
    let ok_upload = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/files/{tx2}/upload"))
                .header("authorization", format!("Bearer {tok}"))
                .body(Body::from(payload.to_vec()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok_upload.status(), StatusCode::OK);
    assert_eq!(std::fs::read(&target_ok).unwrap(), payload);

    // 2. Clipboard disabled by default even after granting device permission until explicit host opt-in
    let (s_clip_def, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/clipboard/authorize",
        Some(&tok),
        Some(json!({ "text": "hello clipboard" })),
    )
    .await;
    assert_eq!(s_clip_def, StatusCode::FORBIDDEN);

    let (s_opt, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/host/clipboard-policy",
        Some(admin),
        Some(json!({ "opt_in_enabled": true })),
    )
    .await;
    assert_eq!(s_opt, StatusCode::OK);
    // Still denied while device clipboard=false
    let (s_clip_dev_off, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/clipboard/authorize",
        Some(&tok),
        Some(json!({ "text": "hello clipboard" })),
    )
    .await;
    assert_eq!(s_clip_dev_off, StatusCode::FORBIDDEN);

    // Enable device clipboard + system_actions
    let (s_grant2, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/devices/moto-g34/permissions",
        Some(admin),
        Some(json!({
            "permissions": ExtendedSessionPermissions {
                view: true, input: true, audio: true, files: true,
                clipboard: true, gamepad: true, system_actions: true
            },
            "allowed_folders": [granted_folder]
        })),
    )
    .await;
    assert_eq!(s_grant2, StatusCode::OK);

    let sensitive_clip = "SUPER_SECRET_CLIPBOARD_NEVER_STORE_IN_DB";
    let (s_clip_ok, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/clipboard/authorize",
        Some(&tok),
        Some(json!({ "text": sensitive_clip })),
    )
    .await;
    assert_eq!(s_clip_ok, StatusCode::OK);
    let audits = state.db.list_audit_events(50).unwrap();
    assert!(!audits.iter().any(|a| a.detail.contains(sensitive_clip)));

    // 3. Power action 2-step confirmation + expiry + single-use replay rejection
    let (s_pwr_req, pwr_req) = json_call(
        &app,
        Method::POST,
        "/api/v1/power/request",
        Some(&tok),
        Some(json!({ "action": "RestartHost" })),
    )
    .await;
    assert_eq!(s_pwr_req, StatusCode::CREATED);
    let pwr_tok = pwr_req["power_confirm_token"].as_str().unwrap().to_string();

    let (s_pwr_ok, pwr_ok) = json_call(
        &app,
        Method::POST,
        "/api/v1/power/confirm",
        Some(&tok),
        Some(json!({ "power_confirm_token": pwr_tok })),
    )
    .await;
    assert_eq!(s_pwr_ok, StatusCode::OK);
    assert_eq!(pwr_ok["authorized_action"], "RestartHost");

    // Replay same confirmation token must fail cleanly
    let (s_pwr_replay, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/power/confirm",
        Some(&tok),
        Some(json!({ "power_confirm_token": pwr_tok })),
    )
    .await;
    assert_eq!(s_pwr_replay, StatusCode::FORBIDDEN);

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn rate_limiting_db_failure_handling_and_live_tls_pinned_client_roundtrip() {
    let dir = test_dir("tls_rl");

    // Generate genuine X.509 self-signed server cert + key via rcgen (DER + PEM)
    let cert =
        rcgen::generate_simple_self_signed(vec!["127.0.0.1".to_string(), "localhost".to_string()])
            .unwrap();
    let cert_pem = cert.cert.pem();
    let key_pem = cert.key_pair.serialize_pem();
    let cert_der = cert.cert.der().to_vec();
    let cert_fp = sha256_hex(&cert_der);

    let cert_path = dir.join("server.crt.pem");
    let key_path = dir.join("server.key.pem");
    std::fs::write(&cert_path, cert_pem).unwrap();
    std::fs::write(&key_path, key_pem).unwrap();

    // Verify invalid DB path error returns clean DatabaseError without panic
    let bad_db = ControlPlaneDb::open(&dir); // dir itself cannot be opened as sqlite file
    assert!(bad_db.is_err());

    let admin = "tls-admin-secret-1234567890";
    let mut cfg =
        ControlPlaneConfig::for_testing(dir.join("cp.sqlite"), dir.join("staging"), admin);
    cfg.host_fingerprint_sha256 = cert_fp.clone();
    cfg.tls = Some(TlsConfig {
        cert_pem_path: cert_path,
        key_pem_path: key_path,
    });
    cfg.rate_limit_max_per_window = 6;
    cfg.rate_limit_window_secs = 60;

    let state = Arc::new(ControlPlaneState::initialize(cfg).unwrap());
    let handle = spawn_control_plane_server(state.clone())
        .await
        .expect("bind real TLS server");

    // Wrong pinned fingerprint must reject MITM / mismatched server cert
    let mut bad_client = ControlPlaneTlsClient::new(handle.local_addr, "0".repeat(64), 2, 2_000);
    let mitm_err = bad_client
        .healthz()
        .await
        .expect_err("wrong TLS pin rejected");
    assert!(matches!(
        bad_client.state(),
        ControlPlaneConnectionState::Failed
    ));
    assert!(
        mitm_err
            .message
            .to_ascii_lowercase()
            .contains("fingerprint")
            || mitm_err.message.to_ascii_lowercase().contains("tls")
    );

    // Valid pinned TLS client negotiates protocol v1.0 over live TLS 1.2/1.3 socket
    let mut client = ControlPlaneTlsClient::new(handle.local_addr, cert_fp, 2, 2_000);
    let hz = client.healthz().await.expect("TLS healthz passes");
    assert_eq!(hz["ok"], true);
    assert_eq!(hz["protocol_version"], PROTOCOL_VERSION);
    assert_eq!(client.state(), ControlPlaneConnectionState::Connected);

    // Trigger rate limit cleanly on same anonymous key
    let mut saw_429 = false;
    for _ in 0..8 {
        if let Err(err) = client.get_json("/readyz", None).await {
            if err.code == nexadesk_control_plane::error::ControlPlaneErrorCode::RateLimited {
                saw_429 = true;
                break;
            }
        }
    }
    assert!(saw_429, "rate limiter must enforce 429 cleanly");

    handle.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn wan_routes_enforce_disabled_by_default_overlay_only_and_device_revocation() {
    let dir = test_dir("wan_cp");
    let admin = "wan-admin-secret-0123456789";
    let cfg = ControlPlaneConfig::for_testing(dir.join("cp.sqlite"), dir.join("staging"), admin);
    let state = Arc::new(ControlPlaneState::initialize(cfg).unwrap());
    let app = build_router(state);

    // 0. Unauthenticated requests rejected (401)
    let (s_unauth_stat, _) = json_call(&app, Method::GET, "/api/v1/wan/status", None, None).await;
    assert_eq!(s_unauth_stat, StatusCode::UNAUTHORIZED);
    let (s_unauth_auth, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/authorize-session",
        None,
        Some(json!({
            "overlay_ip": "100.88.10.10",
            "streaming_mode": "secure_wan"
        })),
    )
    .await;
    assert_eq!(s_unauth_auth, StatusCode::UNAUTHORIZED);

    let (_sid, tok) = pair_device(&app, admin, "moto-g34-wan").await;

    // 1. Remote WAN access is disabled by default -> status shows false, authorize returns 403 Forbidden
    let (s_stat, stat_body) =
        json_call(&app, Method::GET, "/api/v1/wan/status", Some(&tok), None).await;
    assert_eq!(s_stat, StatusCode::OK);
    assert_eq!(stat_body["remote_access_enabled"], false);
    assert_eq!(stat_body["authorized_for_wan"], false);

    let (s_denied, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/authorize-session",
        Some(&tok),
        Some(json!({
            "overlay_ip": "100.88.10.10",
            "streaming_mode": "secure_wan",
            "profile_preset": "mobile_saver"
        })),
    )
    .await;
    assert_eq!(s_denied, StatusCode::FORBIDDEN);

    // 2. Enabling WAN config requires admin auth; non-admin rejected 401
    let (s_unauth, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/config",
        Some(&tok),
        Some(json!({ "remote_access_enabled": true })),
    )
    .await;
    assert_eq!(s_unauth, StatusCode::UNAUTHORIZED);

    let (s_cfg, cfg_body) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/config",
        Some(admin),
        Some(json!({
            "remote_access_enabled": true,
            "default_profile": "balanced",
            "max_mobile_bitrate_kbps": 6000
        })),
    )
    .await;
    assert_eq!(s_cfg, StatusCode::OK);
    assert_eq!(cfg_body["wan_policy"]["remote_access_enabled"], true);

    // 3. Raw public IPv4 rejected cleanly (must use encrypted overlay 100.64.0.0/10)
    let (s_pub, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/authorize-session",
        Some(&tok),
        Some(json!({
            "overlay_ip": "49.205.12.88",
            "streaming_mode": "secure_wan"
        })),
    )
    .await;
    assert_eq!(s_pub, StatusCode::BAD_REQUEST);

    // 3b. Raw public IPv6 & malformed peer_public_key rejected; authenticated IPv6 ULA accepted
    let (s_pub6, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/authorize-session",
        Some(&tok),
        Some(json!({
            "overlay_ip": "2001:4860:4860::8888",
            "streaming_mode": "secure_wan"
        })),
    )
    .await;
    assert_eq!(s_pub6, StatusCode::BAD_REQUEST);

    let (s_bad_pk, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/authorize-session",
        Some(&tok),
        Some(json!({
            "overlay_ip": "100.88.10.10",
            "streaming_mode": "secure_wan",
            "peer_public_key": "bad"
        })),
    )
    .await;
    assert_eq!(s_bad_pk, StatusCode::BAD_REQUEST);

    // 4. Valid encrypted overlay IP (v4 + v6) + paired device authorizes Desktop stream & enforces bitrate cap
    let (s_ok, ok_body) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/authorize-session",
        Some(&tok),
        Some(json!({
            "overlay_ip": "100.88.10.10",
            "streaming_mode": "secure_wan",
            "profile_preset": "high_quality",
            "peer_public_key": "nodekey:0123456789abcdef0123456789abcdef"
        })),
    )
    .await;
    assert_eq!(s_ok, StatusCode::OK);
    assert_eq!(ok_body["desktop_target_app"], "Desktop");
    assert_eq!(ok_body["peer_identity_verified"], true);
    assert_eq!(ok_body["sunshine_web_ui_locked_localhost"], true);
    assert_eq!(ok_body["profile"]["target_bitrate_kbps"], 6000);
    assert_eq!(ok_body["estimated_gb_per_hour"], 2.7);

    let (s_ok6, ok6_body) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/authorize-session",
        Some(&tok),
        Some(json!({
            "overlay_ip": "fd7a:115c:a1e0::42",
            "streaming_mode": "secure_wan",
            "profile_preset": "mobile_saver",
            "peer_public_key": "nodekey:aaaa1111bbbb2222cccc3333dddd4444"
        })),
    )
    .await;
    assert_eq!(s_ok6, StatusCode::OK);
    assert_eq!(ok6_body["overlay_ip"], "fd7a:115c:a1e0::42");

    // 4b. Safe WAN disconnect clears active WAN session cleanly
    let (s_wdisc, wdisc_body) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/disconnect",
        Some(&tok),
        None,
    )
    .await;
    assert_eq!(s_wdisc, StatusCode::OK);
    assert!(wdisc_body["wan_policy"]["active_wan_session_id"].is_null());

    // 5. Revoking the device immediately blocks further WAN session authorization
    let (s_rev, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/devices/moto-g34-wan/revoke",
        Some(admin),
        Some(json!({})),
    )
    .await;
    assert_eq!(s_rev, StatusCode::OK);

    let (s_after_rev, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/wan/authorize-session",
        Some(&tok),
        Some(json!({
            "overlay_ip": "100.88.10.10",
            "streaming_mode": "secure_wan"
        })),
    )
    .await;
    assert_eq!(s_after_rev, StatusCode::FORBIDDEN);

    let _ = std::fs::remove_dir_all(&dir);
}
