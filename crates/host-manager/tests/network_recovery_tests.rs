use nexadesk_host_manager::{
    ConnectionState, NetworkFailoverController, NetworkPathCandidate, PathKind, PathQualityMetrics,
};

fn path(
    id: &str,
    kind: PathKind,
    ip: &str,
    reachable: bool,
    public_profile: bool,
) -> NetworkPathCandidate {
    NetworkPathCandidate {
        id: id.to_string(),
        adapter_name: id.to_string(),
        kind,
        ip_address: ip.to_string(),
        network_profile: if public_profile { "Public" } else { "Private" }.to_string(),
        vpn_provider: if matches!(kind, PathKind::TrustedVpnOverlay) {
            Some("Tailscale".to_string())
        } else {
            None
        },
        nominal_link_mbps: Some(72.2),
        is_wifi_24ghz: matches!(kind, PathKind::DirectLanWifi),
        sunshine_reachable: reachable,
    }
}

fn metrics(id: &str, loss_pct: f32, jitter_ms: f32, p95_rtt_ms: f32) -> PathQualityMetrics {
    PathQualityMetrics {
        path_id: id.to_string(),
        rtt_ms: Some((p95_rtt_ms * 0.7).max(1.0)),
        p95_rtt_ms: Some(p95_rtt_ms),
        jitter_ms: Some(jitter_ms),
        packet_loss_pct: Some(loss_pct),
        available_bandwidth_mbps: Some(25.0),
        consecutive_failures: if loss_pct >= 2.0 { 3 } else { 0 },
        stable_windows: if loss_pct == 0.0 { 10 } else { 0 },
    }
}

#[test]
fn test_outage_to_connection_failed_then_restoration_verified_recovered() {
    let mut ctrl = NetworkFailoverController::default();

    let wifi_up = vec![path(
        "wifi",
        PathKind::DirectLanWifi,
        "10.227.248.12",
        true,
        false,
    )];
    let healthy_m = vec![metrics("wifi", 0.0, 2.0, 12.0)];

    // Initial selection -> active connected
    let d1 = ctrl.evaluate(&wifi_up, &healthy_m, 100);
    assert_eq!(d1.state, ConnectionState::LanAvailable);
    assert!(ctrl.session_state_consistent);

    let d2 = ctrl.evaluate(&wifi_up, &healthy_m, 102);
    assert_eq!(d2.state, ConnectionState::LanConnected);
    assert_eq!(ctrl.retry_attempts, 0);

    // Complete outage -> ConnectionFailed + awaits recovery verification
    let wifi_down = vec![path(
        "wifi",
        PathKind::DirectLanWifi,
        "10.227.248.12",
        false,
        false,
    )];
    let d3 = ctrl.evaluate(&wifi_down, &[], 110);
    assert_eq!(d3.state, ConnectionState::ConnectionFailed);
    assert!(!ctrl.awaiting_recovery_verification);
    assert!(!ctrl.session_state_consistent);
    assert_eq!(ctrl.retry_attempts, 1);

    // Second outage tick increments retry counter without duplicating incident spam
    let d4 = ctrl.evaluate(&wifi_down, &[], 115);
    assert_eq!(d4.state, ConnectionState::ConnectionFailed);
    assert_eq!(ctrl.retry_attempts, 2);

    // Restoration -> restores LanConnected cleanly and clears inconsistency
    let d5 = ctrl.evaluate(&wifi_up, &healthy_m, 120);
    assert_eq!(d5.state, ConnectionState::LanConnected);
    assert!(ctrl.session_state_consistent);
    assert_eq!(ctrl.retry_attempts, 0);
    assert!(!ctrl.awaiting_recovery_verification);
    assert!(ctrl
        .incident_log()
        .iter()
        .any(|l| l.contains("CONNECTION_FAILED")));
    assert!(ctrl.incident_log().iter().any(|l| l.contains("RESTORED")));
}

#[test]
fn test_duplicate_reconnect_suppression_and_session_end_cleanup() {
    let mut ctrl = NetworkFailoverController::default();

    let both = vec![
        path(
            "wifi",
            PathKind::DirectLanWifi,
            "10.227.248.12",
            true,
            false,
        ),
        path(
            "vpn",
            PathKind::TrustedVpnOverlay,
            "100.64.0.10",
            true,
            false,
        ),
    ];
    let ok = vec![
        metrics("wifi", 0.0, 3.0, 14.0),
        metrics("vpn", 0.0, 4.0, 22.0),
    ];
    let _ = ctrl.evaluate(&both, &ok, 10);

    let wifi_bad = vec![
        metrics("wifi", 6.0, 35.0, 140.0),
        metrics("vpn", 0.0, 4.0, 22.0),
    ];
    for t in [12, 14, 16] {
        let d = ctrl.evaluate(&both, &wifi_bad, t);
        if d.state == ConnectionState::FailingOver {
            assert!(d.moonlight_reconnect_required);
            assert_eq!(
                ctrl.pending_reconnect_endpoint.as_deref(),
                Some("100.64.0.10")
            );
        }
    }

    // If a distinct backup adapter happens to resolve to the same already-pending endpoint IP,
    // duplicate prompt must be suppressed instead of re-alerting the user.
    let vpn_dup = vec![
        path(
            "vpn",
            PathKind::TrustedVpnOverlay,
            "100.64.0.10",
            true,
            false,
        ),
        path(
            "vpn_alias",
            PathKind::TrustedVpnOverlay,
            "100.64.0.10",
            true,
            false,
        ),
    ];
    let vpn_bad_alias_good = vec![
        metrics("vpn", 8.0, 40.0, 160.0),
        metrics("vpn_alias", 0.0, 3.0, 18.0),
    ];
    let _ = ctrl.evaluate(&vpn_dup, &vpn_bad_alias_good, 70);
    let _ = ctrl.evaluate(&vpn_dup, &vpn_bad_alias_good, 72);
    let d_suppressed = ctrl.evaluate(&vpn_dup, &vpn_bad_alias_good, 74);
    assert_eq!(d_suppressed.state, ConnectionState::FailingOver);
    assert!(!d_suppressed.moonlight_reconnect_required);
    assert!(ctrl
        .incident_log()
        .iter()
        .any(|l| l.contains("DUPLICATE_RECONNECT_SUPPRESSED")));

    // End of session leaves no stale pending reconnect, retry count, or error state.
    ctrl.reset_on_session_end();
    assert_eq!(ctrl.state, ConnectionState::Discovering);
    assert!(ctrl.active_path_id.is_none());
    assert!(ctrl.pending_reconnect_endpoint.is_none());
    assert_eq!(ctrl.retry_attempts, 0);
    assert!(ctrl.session_state_consistent);
}
