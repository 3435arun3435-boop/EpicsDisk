use axum::body::Body;
use axum::http::{Request, StatusCode};
use nexadesk_client_core::connectivity::ExtendedSessionPermissions;
use nexadesk_client_core::sha256_hex;
use nexadesk_control_plane::config::{ControlPlaneConfig, TlsConfig};
use nexadesk_control_plane::db::{ControlPlaneDb, RegisterDeviceParams};
use nexadesk_control_plane::routes::{build_router, ControlPlaneState};
use nexadesk_control_plane::telemetry::redact_control_plane_secrets;
use std::path::PathBuf;
use std::sync::Arc;
use tower::ServiceExt;

fn test_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nexadesk_cp_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn config_validation_rejects_non_loopback_without_tls_and_wildcard_binds() {
    let dir = test_temp_dir("cfg");
    let mut cfg = ControlPlaneConfig::for_testing(
        dir.join("cp.db"),
        dir.join("staging"),
        "test-admin-secret-0123456789",
    );
    cfg.bind_addr = "10.179.80.12:8443".parse().unwrap();
    cfg.tls = None;
    let err = cfg
        .validate()
        .expect_err("LAN IP without TLS must be rejected");
    assert!(err.to_string().contains("TLS"));

    cfg.bind_addr = "0.0.0.0:8443".parse().unwrap();
    cfg.tls = Some(TlsConfig {
        cert_pem_path: dir.join("cert.pem"),
        key_pem_path: dir.join("key.pem"),
    });
    let err_wild = cfg
        .validate()
        .expect_err("wildcard bind disallowed by default");
    assert!(err_wild.to_string().contains("wildcard"));

    // Valid loopback config passes
    let ok_cfg = ControlPlaneConfig::for_testing(
        dir.join("cp.db"),
        dir.join("staging"),
        "test-admin-secret-0123456789",
    );
    assert!(ok_cfg.validate().is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sqlite_migrations_constraints_and_restart_recovery_work_deterministically() {
    let dir = test_temp_dir("db");
    let db_path = dir.join("control_plane.sqlite");

    {
        let db = ControlPlaneDb::open(&db_path).expect("open & migrate");
        let fp = sha256_hex(b"device-pub-key-1");
        db.register_device(RegisterDeviceParams {
            device_id: "moto-g34".to_string(),
            host_id: "win-host-1".to_string(),
            device_name: "Moto G34 5G".to_string(),
            device_type: "android".to_string(),
            public_identity_sha256: fp.clone(),
            now_secs: 1000,
            expires_at_secs: Some(5000),
            permissions: ExtendedSessionPermissions::default(),
            allowed_folders: Vec::new(),
        })
        .expect("initial registration");

        // Duplicate (host_id, public_identity_sha256) rejected by DB UNIQUE constraint!
        let dup_err = db
            .register_device(RegisterDeviceParams {
                device_id: "moto-g34-clone".to_string(),
                host_id: "win-host-1".to_string(),
                device_name: "Spoof".to_string(),
                device_type: "android".to_string(),
                public_identity_sha256: fp,
                now_secs: 1005,
                expires_at_secs: Some(5000),
                permissions: ExtendedSessionPermissions::default(),
                allowed_folders: Vec::new(),
            })
            .expect_err("duplicate public key identity must fail");
        assert!(dup_err.is_conflict_or_constraint());
    }

    // Reopen existing DB after simulated restart -> data & migration state preserved
    let db2 = ControlPlaneDb::open(&db_path).expect("reopen cleanly");
    assert_eq!(db2.schema_version().unwrap(), 1);
    let dev = db2
        .get_device("moto-g34")
        .unwrap()
        .expect("device persisted");
    assert_eq!(dev.device_name, "Moto G34 5G");
    assert!(!dev.revoked);

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn healthz_readyz_request_ids_limits_and_secret_scrubbing() {
    let dir = test_temp_dir("http");
    let cfg = ControlPlaneConfig::for_testing(
        dir.join("cp.sqlite"),
        dir.join("staging"),
        "admin-tok-xyz-1234567890",
    );
    let state = Arc::new(ControlPlaneState::initialize(cfg).expect("init control plane"));
    let app = build_router(state);

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .header("x-correlation-id", "corr-abc-99")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.headers().contains_key("x-request-id"));
    assert_eq!(
        resp.headers().get("x-correlation-id").unwrap(),
        "corr-abc-99"
    );

    let ready = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/readyz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ready.status(), StatusCode::OK);

    // Oversized body (> max_request_bytes) rejected cleanly before app parsing
    let huge = vec![b'a'; 600 * 1024];
    let big_resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/pairing/confirm")
                .header("content-type", "application/json")
                .body(Body::from(huge))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(big_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);

    // Log redaction never leaks bearer tokens, PINs, or postgres/sqlite secret strings
    let raw = "Authorization: Bearer secret-tok-99 pin=482910 postgres://user:pass@localhost/db";
    let cleaned = redact_control_plane_secrets(raw);
    assert!(!cleaned.contains("secret-tok-99"));
    assert!(!cleaned.contains("482910"));
    assert!(!cleaned.contains("pass@"));

    let _ = std::fs::remove_dir_all(&dir);
}
