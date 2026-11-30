# NexaDesk — Phase 5 Acceptance Checklist

**Overall Gate Status:** **MILESTONE 1 SOFTWARE VERIFIED / HARDWARE & V-1 VALIDATION PENDING**

---

## Automated Software Verification
- [x] `crates/controller-core` tests PASS (`4/4`: button transitions, radial dead-zone & outer saturation clamping, trigger normalization, profile schema v1->v2 migration, unmatched-device profile isolation, hot-plug connect/disconnect/reconnect, anti-stuck state zeroing, haptic fallback (`trigger_haptics = false`), disconnect rumble stop, and multi-controller slot stability).
- [x] `client-core <-> controller-core` session ownership check PASS (rejects controller input when `SessionState != GamingActive/DesktopActive` or `SessionPermissions.input == false`).
- [x] Android `AndroidControllerBridge` JUnit tests PASS (`DesktopTouchAndControllerTest`: `ClientDevice` origin isolation + neutral reset).

## Physical Controller & Haptics Validation (`PHYSICAL VALIDATION PENDING`)
- [ ] Xbox-compatible controller via Android Bluetooth and/or USB OTG in live gaming session.
- [ ] Generic USB/Bluetooth HID controller remapping & radial calibration UI test.
- [ ] DualShock / DualSense runtime capability & graceful trigger-haptic fallback check (where hardware available).
- [ ] Multi-controller + mid-game USB/BT hot-unplug anti-stuck verification & clean rumble stop (`0, 0`).
- [ ] Explicit owner sign-off on host-side virtual gamepad backend licensing/driver path (`V-1`).
