# Phase 4 — Client Applications & Adaptive UI

## Objective
Deliver the unified Android and macOS client experiences with real engine connections.

## Workstreams
- Android: Kotlin + Jetpack Compose, native Moonlight integration evaluation, Desktop Mode adapter and landscape streaming.
- macOS: Tauri desktop shell with native video surface / engine viewer, keyboard, mouse, trackpad and full-screen behavior.
- Detection: OS, device class, orientation, window size, touch, pointer, keyboard, controller and decoder capability.
- UI defaults: Android phone Gaming-first; MacBook Desktop-first; Android tablet adaptive.
- Manual mode switch always available; preference saved per device.
- Accessible UI, localization-ready strings, keyboard navigation and connection diagnostics.

## Deliverables
- Android client alpha.
- macOS client alpha.
- Device detection service and manual override.
- Real engine session launch and viewer flow.

## Exit gate
The correct UI profile is selected from native device information, user override wins, and real sessions work without routing raw video frames through a JavaScript bridge.
