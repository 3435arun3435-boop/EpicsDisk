use nexadesk_client_core::{ClientSessionStateMachine, SessionEvent};
use nexadesk_controller_core::{
    apply_radial_deadzone, migrate_profile_from_json, ControllerCapabilities, ControllerDescriptor,
    ControllerInputEvent, ControllerManager, ControllerMappingProfile, ControllerProfileKind,
    HapticCommand, HapticDispatchOutcome, HapticsPreferences, InputOrigin, NormalizedButton,
    ProfileError, RawControllerInput, StickCalibration, TransportKind,
};
use nexadesk_host_manager::{EngineMode, SessionPermissions};
use std::collections::{BTreeMap, BTreeSet};

fn xbox_otg_desc(id: &str) -> ControllerDescriptor {
    ControllerDescriptor {
        session_scoped_id: id.to_string(),
        display_name: "Xbox 360 OTG".to_string(),
        origin: InputOrigin::ClientDevice {
            client_device_id: "moto-g34".to_string(),
        },
        vendor_id: Some(0x045e),
        product_id: Some(0x028e),
        transport: TransportKind::UsbOtg,
        profile_kind: ControllerProfileKind::XInput,
        capabilities: ControllerCapabilities {
            dual_rumble: true,
            trigger_rumble: false,
            analog_triggers: true,
            gyro: false,
            battery_reporting: false,
        },
        battery_pct: None,
    }
}

fn active_gaming_session() -> ClientSessionStateMachine {
    let mut sm = ClientSessionStateMachine::default();
    sm.apply(SessionEvent::BeginDiscovery).unwrap();
    sm.apply(SessionEvent::HostConnected).unwrap();
    sm.apply(SessionEvent::BeginAuthentication).unwrap();
    sm.apply(SessionEvent::AuthenticatedReady).unwrap();
    sm.apply(SessionEvent::RequestStartMode(EngineMode::Gaming))
        .unwrap();
    sm.apply(SessionEvent::ModeStreamStarted(EngineMode::Gaming))
        .unwrap();
    sm
}

#[test]
fn radial_deadzone_prevents_drift_saturates_cleanly_and_handles_nan() {
    assert_eq!(
        apply_radial_deadzone(0.05, 0.05, 0.12, 0.95, 1.0, false),
        (0.0, 0.0)
    );
    let (dx, dy) = apply_radial_deadzone(f32::NAN, f32::INFINITY, 0.1, 1.0, 1.0, false);
    assert_eq!((dx, dy), (0.0, 0.0));

    let (sx, sy) = apply_radial_deadzone(0.95, 0.95, 0.1, 0.9, 1.0, true);
    let mag = (sx * sx + sy * sy).sqrt();
    assert!((mag - 1.0).abs() < 0.01);
    assert!(sy < 0.0, "inverted Y must flip sign cleanly");
}

#[test]
fn profile_migration_and_unrelated_device_isolation() {
    let v1_json = r#"{
        "profile_id": "xbox-custom",
        "vendor_id": 1118,
        "product_id": 654,
        "deadzone": 0.12,
        "remap": { "south": "east" }
    }"#;
    let migrated = migrate_profile_from_json(v1_json, ControllerProfileKind::XInput).unwrap();
    assert_eq!(migrated.schema_version, 2);
    assert!((migrated.calibration.inner_deadzone - 0.12).abs() < 0.001);
    assert_eq!(
        migrated.button_remap.get(&NormalizedButton::South),
        Some(&NormalizedButton::East)
    );

    let mut mgr = ControllerManager::default();
    mgr.on_connected(xbox_otg_desc("pad-1"));
    assert!(mgr.apply_profile("pad-1", migrated.clone()).is_ok());

    // Unrelated DualSense device must reject applying Xbox XInput VID/PID profile.
    let ds = ControllerDescriptor {
        session_scoped_id: "pad-2".to_string(),
        display_name: "DualSense".to_string(),
        origin: InputOrigin::HostDirect,
        vendor_id: Some(0x054c),
        product_id: Some(0x0ce6),
        transport: TransportKind::Bluetooth,
        profile_kind: ControllerProfileKind::DualSense,
        capabilities: ControllerCapabilities {
            dual_rumble: true,
            trigger_rumble: true,
            analog_triggers: true,
            gyro: true,
            battery_reporting: true,
        },
        battery_pct: Some(85),
    };
    mgr.on_connected(ds);
    assert_eq!(
        mgr.apply_profile("pad-2", migrated),
        Err(ProfileError::DeviceMismatch)
    );
}

#[test]
fn hotplug_session_gating_deduplication_teardown_and_haptic_fallback() {
    let mut mgr = ControllerManager::default();
    let slot0 = mgr.on_connected(xbox_otg_desc("pad-otg"));
    assert_eq!(slot0, 0);

    // Distinct origin HostDirect gets slot 1 without overwriting ClientDevice slot 0.
    let mut host_pad = xbox_otg_desc("pad-host");
    host_pad.origin = InputOrigin::HostDirect;
    let slot1 = mgr.on_connected(host_pad);
    assert_eq!(slot1, 1);

    let session = active_gaming_session();
    let view_only = SessionPermissions {
        view: true,
        input: false,
        audio: true,
    };

    let mut raw = RawControllerInput::default();
    raw.raw_buttons.insert(NormalizedButton::South);
    raw.left_x = 0.5;
    raw.right_trigger = 0.8;

    assert!(mgr
        .process_input("pad-otg", &raw, &session, &view_only)
        .is_err());

    let allow = SessionPermissions::default();
    let (_, st1, ev1) = mgr
        .process_input("pad-otg", &raw, &session, &allow)
        .unwrap();
    assert!(st1.buttons.contains(&NormalizedButton::South));
    assert_eq!(
        ev1,
        vec![ControllerInputEvent::ButtonDown(NormalizedButton::South)]
    );

    // Repeating same held button must NOT emit duplicate ButtonDown.
    let (_, _, ev2) = mgr
        .process_input("pad-otg", &raw, &session, &allow)
        .unwrap();
    assert!(ev2.is_empty());

    // Trigger haptics gracefully fall back on Xbox 360 (trigger_rumble = false), never faking triggers.
    let prefs = HapticsPreferences {
        enabled: true,
        strength_pct: 80,
        allow_phone_vibration_fallback: true,
    };
    let h = mgr
        .evaluate_haptics(
            "pad-otg",
            HapticCommand::TriggerEffect {
                left: 1.0,
                right: 0.5,
            },
            &prefs,
        )
        .unwrap();
    assert!(matches!(
        h,
        HapticDispatchOutcome::FallbackBasicRumble { .. }
    ));

    // Disconnect zero-resets held buttons/axes and emits StopAll.
    let (disc_slot, neutral, stop_cmd) = mgr.on_disconnected("pad-otg").unwrap();
    assert_eq!(disc_slot, 0);
    assert!(neutral.buttons.is_empty());
    assert_eq!(neutral.left_x, 0.0);
    assert_eq!(stop_cmd, HapticCommand::StopAll);

    // Remaining host controller torn down cleanly on session end.
    let torn_down = mgr.teardown_all_active_inputs();
    assert_eq!(torn_down.len(), 1);
    assert_eq!(torn_down[0].2, HapticCommand::StopAll);
}

#[test]
fn phone_vibration_fallback_never_claims_controller_hardware_rumble() {
    let generic_no_rumble = ControllerCapabilities::default();
    let prefs_no_phone = HapticsPreferences {
        enabled: true,
        strength_pct: 100,
        allow_phone_vibration_fallback: false,
    };
    assert!(matches!(
        nexadesk_controller_core::dispatch_haptics(
            &generic_no_rumble,
            HapticCommand::Rumble {
                low_freq: 0.7,
                high_freq: 0.3
            },
            &prefs_no_phone
        ),
        HapticDispatchOutcome::SuppressedUnavailable(_)
    ));

    let prefs_phone = HapticsPreferences {
        enabled: true,
        strength_pct: 50,
        allow_phone_vibration_fallback: true,
    };
    assert!(matches!(
        nexadesk_controller_core::dispatch_haptics(
            &generic_no_rumble,
            HapticCommand::Rumble {
                low_freq: 0.8,
                high_freq: 0.4
            },
            &prefs_phone
        ),
        HapticDispatchOutcome::PhoneFallbackOnly { .. }
    ));

    // Zero calibration sanity check keeps BTreeMap/BTreeSet unused warnings away:
    let mut prof = ControllerMappingProfile::default_for_descriptor(&xbox_otg_desc("p"));
    prof.calibration = StickCalibration::default();
    prof.button_remap = BTreeMap::new();
    prof.restore_defaults();
    let _s = BTreeSet::<NormalizedButton>::new();
}

#[test]
fn enforces_strict_8_slot_capacity_and_persists_profiles_atomically() {
    let mut mgr = ControllerManager::default();
    for i in 0..8 {
        let slot = mgr
            .try_on_connected(xbox_otg_desc(&format!("pad-{i}")))
            .expect("slots 0..7 must succeed");
        assert_eq!(slot, i as u8);
    }
    assert_eq!(mgr.connected_count(), 8);
    assert_eq!(
        mgr.try_on_connected(xbox_otg_desc("pad-overflow")),
        Err(nexadesk_controller_core::ControllerCapacityError::SlotsFull)
    );
    assert_eq!(mgr.connected_count(), 8);
    assert!(mgr.get("pad-overflow").is_none());

    // Profile persistence across disk reload + VID/PID lookup
    let dir = std::env::temp_dir().join(format!("nexadesk_ctrl_persist_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let prof_path = dir.join("profiles.json");

    let desc = xbox_otg_desc("pad-0");
    let mut custom = ControllerMappingProfile::default_for_descriptor(&desc);
    custom.calibration.inner_deadzone = 0.14;
    custom
        .button_remap
        .insert(NormalizedButton::North, NormalizedButton::West);

    let mut store = nexadesk_controller_core::ControllerProfileStore::default();
    store.upsert_for_descriptor(&desc, custom.clone()).unwrap();
    store.save_to_file(&prof_path).expect("save profile store");

    let (reloaded, warn) =
        nexadesk_controller_core::ControllerProfileStore::load_from_file(&prof_path);
    assert!(warn.is_none());
    let matched = reloaded
        .matching_profile(&desc)
        .expect("saved profile reloads and matches VID/PID");
    assert!((matched.calibration.inner_deadzone - 0.14).abs() < 0.001);
    assert_eq!(
        matched.button_remap.get(&NormalizedButton::North),
        Some(&NormalizedButton::West)
    );

    let _ = std::fs::remove_dir_all(&dir);
}
