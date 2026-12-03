use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use nexadesk_client_core::connectivity::{ExtendedSessionPermissions, QrPairingPayload};
use nexadesk_client_core::{
    compute_pairing_proof, sha256_hex, DeviceIdentity, LocalPipeHostTransport, MockHostTransport,
    PairingChallenge, TransportConfig,
};
use nexadesk_control_plane::config::ControlPlaneConfig;
use nexadesk_control_plane::routes::{build_router, ControlPlaneState};
use nexadesk_control_plane::transport::LocalHostIpcRelay;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tower::ServiceExt;

fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nexadesk_cp_s4_{name}_{}", std::process::id()));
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

#[tokio::test]
async fn duplicate_pairing_brute_force_lockout_malformed_json_and_expired_power_token() {
    let dir = test_dir("edge");
    let admin = "edge-admin-secret-9999999";
    let cfg = ControlPlaneConfig::for_testing(dir.join("cp.sqlite"), dir.join("staging"), admin);
    let state = Arc::new(ControlPlaneState::initialize(cfg).unwrap());
    state.set_clock_for_tests(Some(5_000));
    let app = build_router(state.clone());

    // 1. Malformed JSON returns 400 cleanly
    let bad_json = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/pairing/confirm")
                .header("content-type", "application/json")
                .body(Body::from("{broken json"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_json.status(), StatusCode::BAD_REQUEST);

    // 2. Pair a device
    let (_, ch1) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/challenges",
        Some(admin),
        Some(json!({})),
    )
    .await;
    let qr1 =
        QrPairingPayload::parse_pairing_uri(ch1["pairing_uri"].as_str().unwrap(), 5_000).unwrap();
    let dev = DeviceIdentity {
        device_id: "moto-edge-1".to_string(),
        device_name: "Moto G34".to_string(),
        platform: "android".to_string(),
    };
    let pub_id = sha256_hex(b"unique-hardware-key");
    let proof1 = compute_pairing_proof(
        ch1["pairing_pin"].as_str().unwrap(),
        &PairingChallenge {
            challenge_id: qr1.challenge_id.clone(),
            host_id: qr1.host_id.clone(),
            host_fingerprint_sha256: qr1.host_fingerprint_sha256.clone(),
            nonce_hex: qr1.nonce_hex.clone(),
            issued_at_secs: 5_000,
            expires_at_secs: qr1.expires_at_secs,
            consumed: false,
        },
        &dev,
    );
    let (s_ok, pair_ok) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/confirm",
        None,
        Some(json!({
            "challenge_id": qr1.challenge_id,
            "host_fingerprint_sha256": qr1.host_fingerprint_sha256,
            "device_id": dev.device_id,
            "device_name": dev.device_name,
            "device_type": dev.platform,
            "public_identity_sha256": pub_id,
            "proof_hmac_hex": proof1,
            "engine_mode": "gaming"
        })),
    )
    .await;
    assert_eq!(s_ok, StatusCode::CREATED);
    let sess_tok = pair_ok["session_token"].as_str().unwrap().to_string();

    // 3. Duplicate registration with SAME public_identity_sha256 on a new challenge returns 409 Conflict
    let (_, ch2) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/challenges",
        Some(admin),
        Some(json!({})),
    )
    .await;
    let qr2 =
        QrPairingPayload::parse_pairing_uri(ch2["pairing_uri"].as_str().unwrap(), 5_000).unwrap();
    let dev_clone = DeviceIdentity {
        device_id: "moto-clone-id".to_string(),
        device_name: "Moto Clone".to_string(),
        platform: "android".to_string(),
    };
    let proof_dup = compute_pairing_proof(
        ch2["pairing_pin"].as_str().unwrap(),
        &PairingChallenge {
            challenge_id: qr2.challenge_id.clone(),
            host_id: qr2.host_id.clone(),
            host_fingerprint_sha256: qr2.host_fingerprint_sha256.clone(),
            nonce_hex: qr2.nonce_hex.clone(),
            issued_at_secs: 5_000,
            expires_at_secs: qr2.expires_at_secs,
            consumed: false,
        },
        &dev_clone,
    );
    let (s_dup, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/confirm",
        None,
        Some(json!({
            "challenge_id": qr2.challenge_id,
            "host_fingerprint_sha256": qr2.host_fingerprint_sha256,
            "device_id": dev_clone.device_id,
            "device_name": dev_clone.device_name,
            "device_type": dev_clone.platform,
            "public_identity_sha256": pub_id,
            "proof_hmac_hex": proof_dup,
            "engine_mode": "gaming"
        })),
    )
    .await;
    assert_eq!(s_dup, StatusCode::CONFLICT);

    // 4. Five wrong PIN attempts lock out and cancel challenge
    let (_, ch_bf) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/challenges",
        Some(admin),
        Some(json!({})),
    )
    .await;
    let qr_bf =
        QrPairingPayload::parse_pairing_uri(ch_bf["pairing_uri"].as_str().unwrap(), 5_000).unwrap();
    for _ in 0..5 {
        let (st, _) = json_call(
            &app,
            Method::POST,
            "/api/v1/pairing/confirm",
            None,
            Some(json!({
                "challenge_id": qr_bf.challenge_id,
                "host_fingerprint_sha256": qr_bf.host_fingerprint_sha256,
                "device_id": "brute-dev",
                "device_name": "Brute",
                "device_type": "android",
                "public_identity_sha256": sha256_hex(b"brute-pub"),
                "proof_hmac_hex": "0".repeat(64),
                "engine_mode": "gaming"
            })),
        )
        .await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }
    let (s_locked, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/confirm",
        None,
        Some(json!({
            "challenge_id": qr_bf.challenge_id,
            "host_fingerprint_sha256": qr_bf.host_fingerprint_sha256,
            "device_id": "brute-dev",
            "device_name": "Brute",
            "device_type": "android",
            "public_identity_sha256": sha256_hex(b"brute-pub"),
            "proof_hmac_hex": "0".repeat(64),
            "engine_mode": "gaming"
        })),
    )
    .await;
    assert_eq!(s_locked, StatusCode::CONFLICT);

    // 5. Expired power action confirmation rejected
    let (s_p, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/devices/moto-edge-1/permissions",
        Some(admin),
        Some(json!({
            "permissions": ExtendedSessionPermissions {
                view: true, input: true, audio: true, files: false,
                clipboard: false, gamepad: true, system_actions: true
            }
        })),
    )
    .await;
    assert_eq!(s_p, StatusCode::OK);
    let (_, pwr) = json_call(
        &app,
        Method::POST,
        "/api/v1/power/request",
        Some(&sess_tok),
        Some(json!({ "action": "Sleep" })),
    )
    .await;
    state.set_clock_for_tests(Some(5_100)); // > 60s power TTL
    let (s_pwr_exp, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/power/confirm",
        Some(&sess_tok),
        Some(json!({ "power_confirm_token": pwr["power_confirm_token"] })),
    )
    .await;
    assert_eq!(s_pwr_exp, StatusCode::FORBIDDEN);

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn concurrent_device_registration_service_restart_recovery_and_host_ipc_relay_honesty() {
    let dir = test_dir("restart");
    let db_path = dir.join("cp.sqlite");
    let staging = dir.join("staging");
    let admin = "restart-admin-secret-9999999";

    let mut active_tokens = Vec::new();
    let stale_challenge_id;
    {
        let cfg = ControlPlaneConfig::for_testing(db_path.clone(), staging.clone(), admin);
        let state = Arc::new(ControlPlaneState::initialize(cfg).unwrap());
        state.set_clock_for_tests(Some(8_000));
        let app = build_router(state.clone());

        // Concurrently issue & pair 6 distinct devices
        let mut futs = Vec::new();
        for idx in 0..6 {
            let app_c = app.clone();
            let admin_c = admin.to_string();
            futs.push(tokio::spawn(async move {
                let (_, ch) = json_call(
                    &app_c,
                    Method::POST,
                    "/api/v1/pairing/challenges",
                    Some(&admin_c),
                    Some(json!({})),
                )
                .await;
                let qr =
                    QrPairingPayload::parse_pairing_uri(ch["pairing_uri"].as_str().unwrap(), 8_000)
                        .unwrap();
                let dev_id = format!("dev-{idx}");
                let dev = DeviceIdentity {
                    device_id: dev_id.clone(),
                    device_name: format!("Device {idx}"),
                    platform: "android".to_string(),
                };
                let proof = compute_pairing_proof(
                    ch["pairing_pin"].as_str().unwrap(),
                    &PairingChallenge {
                        challenge_id: qr.challenge_id.clone(),
                        host_id: qr.host_id.clone(),
                        host_fingerprint_sha256: qr.host_fingerprint_sha256.clone(),
                        nonce_hex: qr.nonce_hex.clone(),
                        issued_at_secs: 8_000,
                        expires_at_secs: qr.expires_at_secs,
                        consumed: false,
                    },
                    &dev,
                );
                let (s, body) = json_call(
                    &app_c,
                    Method::POST,
                    "/api/v1/pairing/confirm",
                    None,
                    Some(json!({
                        "challenge_id": qr.challenge_id,
                        "host_fingerprint_sha256": qr.host_fingerprint_sha256,
                        "device_id": dev_id,
                        "device_name": format!("Device {idx}"),
                        "device_type": "android",
                        "public_identity_sha256": sha256_hex(format!("pub-{idx}").as_bytes()),
                        "proof_hmac_hex": proof,
                        "engine_mode": "gaming"
                    })),
                )
                .await;
                assert_eq!(s, StatusCode::CREATED);
                body["session_token"].as_str().unwrap().to_string()
            }));
        }
        for f in futs {
            active_tokens.push(f.await.unwrap());
        }

        // Leave one unconsumed challenge before simulated restart
        let (_, ch_stale) = json_call(
            &app,
            Method::POST,
            "/api/v1/pairing/challenges",
            Some(admin),
            Some(json!({})),
        )
        .await;
        let qr_stale =
            QrPairingPayload::parse_pairing_uri(ch_stale["pairing_uri"].as_str().unwrap(), 8_000)
                .unwrap();
        stale_challenge_id = qr_stale.challenge_id;
    }

    // Reopen fresh ControlPlaneState over same SQLite DB after restart
    let cfg2 = ControlPlaneConfig::for_testing(db_path, staging, admin);
    let state2 = Arc::new(ControlPlaneState::initialize(cfg2).unwrap());
    state2.set_clock_for_tests(Some(8_050));
    let app2 = build_router(state2.clone());

    // Previously paired tokens & device registry remain active across restart
    for tok in &active_tokens {
        let (s, _) = json_call(
            &app2,
            Method::GET,
            "/api/v1/sessions/current",
            Some(tok),
            None,
        )
        .await;
        assert_eq!(s, StatusCode::OK);
    }
    let (_, devs) = json_call(&app2, Method::GET, "/api/v1/devices", Some(admin), None).await;
    assert_eq!(devs["devices"].as_array().unwrap().len(), 6);

    // Pre-restart unconsumed challenge MUST be invalidated on startup
    let stale_row = state2
        .db
        .get_pairing_challenge(&stale_challenge_id)
        .unwrap()
        .unwrap();
    assert!(stale_row.cancelled);

    // LocalHostIpcRelay accurately reports simulated vs real transport
    let sim_relay = LocalHostIpcRelay::new(MockHostTransport::default());
    assert!(sim_relay.is_simulated());
    let real_relay = LocalHostIpcRelay::new(LocalPipeHostTransport::new(
        r"\\.\pipe\nexadesk-nonexistent-cp-test",
        TransportConfig::default(),
    ));
    assert!(!real_relay.is_simulated());

    let _ = std::fs::remove_dir_all(&dir);
}
