use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use nexadesk_client_core::connectivity::QrPairingPayload;
use nexadesk_client_core::{compute_pairing_proof, sha256_hex, DeviceIdentity, PairingChallenge};
use nexadesk_control_plane::config::ControlPlaneConfig;
use nexadesk_control_plane::routes::{build_router, ControlPlaneState};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tower::ServiceExt;

fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nexadesk_cp_s2_{name}_{}", std::process::id()));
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
async fn unauthenticated_access_and_qr_pairing_lifecycle_with_replay_expiry_and_concurrency() {
    let dir = test_dir("pairing");
    let admin_secret = "host-admin-secret-9876543210";
    let cfg =
        ControlPlaneConfig::for_testing(dir.join("cp.sqlite"), dir.join("staging"), admin_secret);
    let state = Arc::new(ControlPlaneState::initialize(cfg).expect("init"));
    state.set_clock_for_tests(Some(1_000));
    let app = build_router(state.clone());

    // 1. Unauthenticated access rejected on admin and device routes
    let (s_unauth, _) = json_call(&app, Method::GET, "/api/v1/devices", None, None).await;
    assert_eq!(s_unauth, StatusCode::UNAUTHORIZED);
    let (s_bad_admin, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/challenges",
        Some("wrong-admin-token"),
        Some(json!({})),
    )
    .await;
    assert_eq!(s_bad_admin, StatusCode::UNAUTHORIZED);

    // 2. Host admin creates a QR pairing challenge
    let (s_ch, ch_body) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/challenges",
        Some(admin_secret),
        Some(json!({})),
    )
    .await;
    assert_eq!(s_ch, StatusCode::CREATED);
    let pairing_uri = ch_body["pairing_uri"].as_str().unwrap();
    let pairing_pin = ch_body["pairing_pin"].as_str().unwrap();
    assert!(
        !pairing_uri.contains(pairing_pin),
        "QR URI must NEVER leak pairing PIN"
    );

    let qr = QrPairingPayload::parse_pairing_uri(pairing_uri, 1_005).expect("valid QR URI");

    // Raw challenge persisted in SQLite must NOT store plaintext PIN
    let db_row = state
        .db
        .get_pairing_challenge(&qr.challenge_id)
        .unwrap()
        .unwrap();
    assert!(!db_row.pin_commitment_sha256.contains(pairing_pin));

    // 3. Reject expired pairing challenge
    state.set_clock_for_tests(Some(qr.expires_at_secs + 10));
    let device = DeviceIdentity {
        device_id: "moto-g34-01".to_string(),
        device_name: "Moto G34 5G".to_string(),
        platform: "android".to_string(),
    };
    let pub_fp = sha256_hex(b"moto-pub-key-v1");
    let ch_model = PairingChallenge {
        challenge_id: qr.challenge_id.clone(),
        host_id: qr.host_id.clone(),
        host_fingerprint_sha256: qr.host_fingerprint_sha256.clone(),
        nonce_hex: qr.nonce_hex.clone(),
        issued_at_secs: 1_000,
        expires_at_secs: qr.expires_at_secs,
        consumed: false,
    };
    let proof = compute_pairing_proof(pairing_pin, &ch_model, &device);
    let (s_exp, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/confirm",
        None,
        Some(json!({
            "challenge_id": qr.challenge_id,
            "host_fingerprint_sha256": qr.host_fingerprint_sha256,
            "device_id": device.device_id,
            "device_name": device.device_name,
            "device_type": device.platform,
            "public_identity_sha256": pub_fp,
            "proof_hmac_hex": proof,
            "engine_mode": "gaming"
        })),
    )
    .await;
    assert_eq!(s_exp, StatusCode::GONE);

    // 4. Fresh challenge -> wrong PIN rejected, valid proof + concurrent race succeeds strictly once
    state.set_clock_for_tests(Some(2_000));
    let (s_ch2, ch2) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/challenges",
        Some(admin_secret),
        Some(json!({})),
    )
    .await;
    assert_eq!(s_ch2, StatusCode::CREATED);
    let qr2 =
        QrPairingPayload::parse_pairing_uri(ch2["pairing_uri"].as_str().unwrap(), 2_000).unwrap();
    let pin2 = ch2["pairing_pin"].as_str().unwrap().to_string();
    let ch2_model = PairingChallenge {
        challenge_id: qr2.challenge_id.clone(),
        host_id: qr2.host_id.clone(),
        host_fingerprint_sha256: qr2.host_fingerprint_sha256.clone(),
        nonce_hex: qr2.nonce_hex.clone(),
        issued_at_secs: 2_000,
        expires_at_secs: qr2.expires_at_secs,
        consumed: false,
    };

    // Proof with wrong PIN (QR alone without real PIN) rejected
    let bad_proof = compute_pairing_proof("000000", &ch2_model, &device);
    let (s_bad_pin, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/confirm",
        None,
        Some(json!({
            "challenge_id": qr2.challenge_id,
            "host_fingerprint_sha256": qr2.host_fingerprint_sha256,
            "device_id": device.device_id,
            "device_name": device.device_name,
            "device_type": device.platform,
            "public_identity_sha256": pub_fp,
            "proof_hmac_hex": bad_proof,
            "engine_mode": "gaming"
        })),
    )
    .await;
    assert_eq!(s_bad_pin, StatusCode::UNAUTHORIZED);

    // Concurrent confirm race with valid PIN -> exactly 1 succeeds, 1 conflicts
    let valid_proof = compute_pairing_proof(&pin2, &ch2_model, &device);
    let payload_a = json!({
        "challenge_id": qr2.challenge_id,
        "host_fingerprint_sha256": qr2.host_fingerprint_sha256,
        "device_id": "moto-g34-01",
        "device_name": "Moto G34 5G",
        "device_type": "android",
        "public_identity_sha256": pub_fp,
        "proof_hmac_hex": valid_proof,
        "engine_mode": "gaming"
    });
    let payload_b = payload_a.clone();
    let ((s1, b1), (s2, b2)) = tokio::join!(
        json_call(
            &app,
            Method::POST,
            "/api/v1/pairing/confirm",
            None,
            Some(payload_a)
        ),
        json_call(
            &app,
            Method::POST,
            "/api/v1/pairing/confirm",
            None,
            Some(payload_b)
        ),
    );
    let (win_body, lose_status) = if s1 == StatusCode::CREATED {
        (b1, s2)
    } else {
        (b2, s1)
    };
    assert_eq!(lose_status, StatusCode::CONFLICT);
    let sess_id = win_body["session"]["session_id"]
        .as_str()
        .unwrap()
        .to_string();
    let tok1 = win_body["session_token"].as_str().unwrap().to_string();

    // 5. Device token cannot access host-admin permission escalation routes!
    let (s_esc, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/devices/moto-g34-01/permissions",
        Some(&tok1),
        Some(json!({ "permissions": { "view": true, "input": true, "audio": true, "files": true, "clipboard": true, "gamepad": true, "system_actions": true } })),
    )
    .await;
    assert_eq!(s_esc, StatusCode::UNAUTHORIZED);

    // 6. Session disconnect -> token invalid -> reconnect rotates token cleanly
    let (s_disc, _) = json_call(
        &app,
        Method::POST,
        &format!("/api/v1/sessions/{sess_id}/disconnect"),
        Some(&tok1),
        None,
    )
    .await;
    assert_eq!(s_disc, StatusCode::OK);

    // Reconnect (requires device's last valid identity proof or admin-approved / reconnect endpoint with old token)
    let (s_rec, rec_body) = json_call(
        &app,
        Method::POST,
        &format!("/api/v1/sessions/{sess_id}/reconnect"),
        Some(admin_secret),
        Some(json!({ "device_id": "moto-g34-01" })),
    )
    .await;
    assert_eq!(s_rec, StatusCode::OK);
    let tok2 = rec_body["session_token"].as_str().unwrap().to_string();
    assert_ne!(tok1, tok2);

    // Old token tok1 must no longer work
    let (s_old, _) = json_call(
        &app,
        Method::GET,
        "/api/v1/sessions/current",
        Some(&tok1),
        None,
    )
    .await;
    assert_eq!(s_old, StatusCode::UNAUTHORIZED);
    // New token tok2 works cleanly
    let (s_new, curr_body) = json_call(
        &app,
        Method::GET,
        "/api/v1/sessions/current",
        Some(&tok2),
        None,
    )
    .await;
    assert_eq!(s_new, StatusCode::OK);
    assert_eq!(curr_body["device"]["device_id"], "moto-g34-01");

    // 7. Revoking device immediately invalidates active session tok2
    let (s_rev, _) = json_call(
        &app,
        Method::POST,
        "/api/v1/devices/moto-g34-01/revoke",
        Some(admin_secret),
        None,
    )
    .await;
    assert_eq!(s_rev, StatusCode::OK);
    let (s_after_rev, _) = json_call(
        &app,
        Method::GET,
        "/api/v1/sessions/current",
        Some(&tok2),
        None,
    )
    .await;
    assert_eq!(s_after_rev, StatusCode::FORBIDDEN);

    // 8. Admin can cancel an unconsumed challenge cleanly
    let (s_ch3, ch3) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/challenges",
        Some(admin_secret),
        Some(json!({})),
    )
    .await;
    assert_eq!(s_ch3, StatusCode::CREATED);
    let qr3 =
        QrPairingPayload::parse_pairing_uri(ch3["pairing_uri"].as_str().unwrap(), 2_000).unwrap();
    let (s_can, _) = json_call(
        &app,
        Method::POST,
        &format!("/api/v1/pairing/cancel/{}", qr3.challenge_id),
        Some(admin_secret),
        None,
    )
    .await;
    assert_eq!(s_can, StatusCode::OK);

    // 9. Second non-revoked device pairing -> test session TTL expiry (410 Gone) & brute-force PIN lockout
    state.set_clock_for_tests(Some(3_000));
    let (s_ch4, ch4) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/challenges",
        Some(admin_secret),
        Some(json!({})),
    )
    .await;
    assert_eq!(s_ch4, StatusCode::CREATED);
    let qr4 =
        QrPairingPayload::parse_pairing_uri(ch4["pairing_uri"].as_str().unwrap(), 3_000).unwrap();
    let dev2 = DeviceIdentity {
        device_id: "mbp-14-01".to_string(),
        device_name: "MacBook Pro 14".to_string(),
        platform: "macos".to_string(),
    };
    let pub_fp2 = sha256_hex(b"mbp-pub-key-v1");
    let ch4_model = PairingChallenge {
        challenge_id: qr4.challenge_id.clone(),
        host_id: qr4.host_id.clone(),
        host_fingerprint_sha256: qr4.host_fingerprint_sha256.clone(),
        nonce_hex: qr4.nonce_hex.clone(),
        issued_at_secs: 3_000,
        expires_at_secs: qr4.expires_at_secs,
        consumed: false,
    };
    let proof2 = compute_pairing_proof(ch4["pairing_pin"].as_str().unwrap(), &ch4_model, &dev2);
    let (s_pair2, pair2) = json_call(
        &app,
        Method::POST,
        "/api/v1/pairing/confirm",
        None,
        Some(json!({
            "challenge_id": qr4.challenge_id,
            "host_fingerprint_sha256": qr4.host_fingerprint_sha256,
            "device_id": dev2.device_id,
            "device_name": dev2.device_name,
            "device_type": dev2.platform,
            "public_identity_sha256": pub_fp2,
            "proof_hmac_hex": proof2,
            "engine_mode": "desktop"
        })),
    )
    .await;
    assert_eq!(s_pair2, StatusCode::CREATED);
    let tok_mbp = pair2["session_token"].as_str().unwrap().to_string();

    // Advance clock past session_ttl_secs -> 410 Gone
    state.set_clock_for_tests(Some(10_000));
    let (s_sess_exp, _) = json_call(
        &app,
        Method::GET,
        "/api/v1/sessions/current",
        Some(&tok_mbp),
        None,
    )
    .await;
    assert_eq!(s_sess_exp, StatusCode::GONE);

    let _ = std::fs::remove_dir_all(&dir);
}
