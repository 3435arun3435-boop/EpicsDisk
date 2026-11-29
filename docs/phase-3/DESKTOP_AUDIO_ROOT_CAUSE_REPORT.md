# Track C — Desktop Audio Root-Cause Report

**Date:** 2026-11-30  
**Upstream Source Inspected:** `.phase2-work/upstream/nexadesk-upstream` (`dollarkillerx/NexaDesk`, commit `1aec0cbb`, `AGPL-3.0-or-later`)  
**Code Status:** **ROOT CAUSE PROVEN IN SOURCE + READ-ONLY AUDIO AUDIT HELPER & UNIT TESTS ADDED (`crates/host-manager/src/desktop_audio.rs`); PHYSICAL AUDIO PLAYBACK REMAINS `NOT TESTED` FOR DESKTOP MODE.**

> [!NOTE]
> Per Milestone 4A rules, Windows default audio devices, `VB-CABLE` routing, and volume/mixer levels were NOT modified. Gaming Mode (`Sunshine` + `VB-CABLE` + `Moonlight`) remains the verified live audio path.

---

## 1. Exact Source-Level Findings (`dollarkillerx/NexaDesk`)

Direct inspection of `nexadesk-upstream` shows a critical split between the **native desktop protocol** (`nexa-session`/`nexa-client`) and the **Chrome browser WebRTC viewer** tested during Phase 2 (`DESK-03`):

### A. Browser Viewer Stack (`nexa-web` + `nexa-web-page` + `nexa-agent/src/web.rs`): Audio Not Implemented
All four layers of the browser viewer omit Desktop audio end-to-end:
1. **Consent & Session Permissions ([nexa-agent/src/web.rs#L186](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-agent/src/web.rs#L186), [#L229](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-agent/src/web.rs#L229)):** Both `ConsentPrompt.perms` and `SessionInfo.perms` hardcode **`audio: false`**. Neither `WebHost` nor `AgentWeb` exposes `audio_capture` or `audio_encoder`.
2. **WebRTC SFU / `str0m` Media Loop ([nexa-web/src/lib.rs#L5](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-web/src/lib.rs#L5), [nexa-web/src/rtc.rs#L595](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-web/src/rtc.rs#L595)):** Architecture doc states `"an H.264 video track, and input on a DataChannel"`, and `rtc.rs` matches **only** `Event::MediaAdded(m) if m.kind == MediaKind::Video => video = Some(m.mid)`. There is no `MediaKind::Audio` track, no Opus payload handler, and no audio feeder in `nexa-web`.
3. **Browser SDP Transceiver ([nexa-web-page/web/app.js#L175](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-web-page/web/app.js#L175)):** Browser peer connection calls only `pc.addTransceiver("video", { direction: "recvonly" })` — no `"audio"` transceiver is ever negotiated.
4. **Browser DOM Video Element ([nexa-web-page/web/index.html#L86](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-web-page/web/index.html#L86)):** Renders `<video id="screen" autoplay playsinline muted></video>` with permanent `muted` attribute and no audio toggle / unmute control.

### B. Native Desktop Client Stack (`nexa-media` + `host_audio.rs` + `session.rs`): WASAPI Loopback Exists With Endpoint Constraints
- [nexa-media/src/windows/audio.rs#L99-L198](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-media/src/windows/audio.rs#L99-L198) implements `WasapiLoopback` capturing `GetDefaultAudioEndpoint(eRender, eConsole)`, converting to `48 kHz` stereo `f32`, framed in `10 ms` Opus (`64 kbps`) datagrams ([nexa-session/src/audio.rs#L18-L27](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-session/src/audio.rs#L18-L27)) via [host_audio.rs#L15-L72](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-agent/src/host_audio.rs#L15-L72).
- **Important Windows caveat even in native mode:** `default_output()` captures strictly Windows' `eRender`/`eConsole` **default** playback endpoint, whereas Sunshine explicitly binds `virtual_sink = CABLE Input (VB-Audio Virtual Cable)`. If an application outputs to a non-default device or if the default render device is absent/disabled on a headless PC, `default_output()` either fails or captures silence.

---

## 2. Implemented Read-Only Audit Module (`crates/host-manager/src/desktop_audio.rs`)

- **`classify_audio_endpoint(name)`:** Non-destructively classifies detected endpoints into `VbCableVirtual`, `PhysicalRender`, or `Other`.
- **`audit_desktop_audio_pipeline(endpoints)`:** Produces `DesktopAudioAuditReport` separating:
  - `native_wasapi_status` (`NativeLoopbackReady` vs `NoActiveRenderEndpoint`),
  - `browser_viewer_status` (strictly `BrowserWebRtcUnimplemented` with exact 4 upstream blockers),
  - `physical_audio_playback_verified` (strictly `false` in Milestone 4A).
- **IPC & CLI Exposure:** `IpcCommand::GetDesktopAudioAudit` and `nexadesk-host-manager --desktop-audio-audit`.

---

## 3. Honest Test Status

- **Automated unit & IPC audit (`milestone4a_tests.rs`):** **PASS** (verifies endpoint classification, native vs browser separation, empty endpoint handling, and `physical_audio_playback_verified == false`).
- **Live Desktop Mode physical audible playback:** **`NOT TESTED`** (blocked in browser mode until Opus WebRTC track + `app.js` audio transceiver + unmute gesture UI are implemented, or native client audio loop is validated in a dedicated Desktop milestone).
