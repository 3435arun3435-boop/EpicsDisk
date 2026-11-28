# Phase 2 Acceptance Checklist

Phase 2 must not be marked complete until evidence is attached to every applicable item.

## Governance and safety
- [ ] Phase 1 report and acceptance gate verified.
- [ ] Correct GitHub origin verified; no duplicate repository created.
- [ ] No force-push, reset, clean or destructive history rewrite.
- [ ] All upstream clones are separate and pinned to tested SHAs.
- [ ] Upstream source was built unmodified before modifications.
- [ ] No paid/EOL driver installed without explicit approval.
- [ ] Third-party license and notices inventory updated.

## Engine POCs
- [ ] Existing NexaDesk project audited and clean-build outcome recorded.
- [ ] RustDesk audited and clean-build outcome recorded.
- [ ] RustDesk Server OSS audited; local POC result recorded if run.
- [ ] Sunshine Windows build/run outcome recorded.
- [ ] Moonlight Android clean-build outcome recorded.
- [ ] Moonlight Qt build outcome recorded where toolchain exists.
- [ ] Windows -> Android gaming LAN stream tested on real devices if available.
- [ ] Desktop remote-control stream and actual input tested on available devices.
- [ ] macOS rows are tested on real supported macOS or explicitly marked not run/blocked.

## Controller and haptics
- [ ] Windows XInput-compatible detection checked.
- [ ] Generic HID mapping checked.
- [ ] Android USB controller checked.
- [ ] Android Bluetooth controller checked.
- [ ] macOS controller discovery checked where Mac exists.
- [ ] Hotplug/disconnect and stuck-input recovery tested.
- [ ] Physical controller rumble tested end-to-end where supported.
- [ ] Trigger haptics recorded separately.
- [ ] Android phone-vibration fallback recorded separately.
- [ ] Host-side virtual controller backend and license blockers documented.

## Reporting and Git
- [ ] `ENGINE_COMPATIBILITY_REPORT.md` complete.
- [ ] `UPSTREAM_BUILD_LOG.md` complete.
- [ ] `CONTROLLER_HAPTICS_TEST_RESULTS.md` complete.
- [ ] `ENGINE_SELECTION_DECISION.md` complete.
- [ ] `PHASE_2_REPORT.md` complete.
- [ ] `DEVELOPMENT_STATUS.md`, `CHANGELOG.md`, `UPSTREAMS.md` updated.
- [ ] Changes committed to Phase 2 feature branch.
- [ ] Changes pushed to correct `origin` if authenticated.
- [ ] Remaining blockers clearly listed.
- [ ] Phase 3 not started.

**Phase 2 status:** NOT STARTED / IN PROGRESS / BLOCKED / COMPLETE
