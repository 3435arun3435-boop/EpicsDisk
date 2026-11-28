# Existing NexaDesk Project — Name and Upstream Review Note

A public GitHub repository already exists at:

https://github.com/dollarkillerx/NexaDesk

Its public README describes a Rust-based remote-control product targeting macOS and Windows, with ScreenCaptureKit / VideoToolbox media, QUIC transport, LAN and Tailscale networking, self-hosted relay, browser access from phones, keyboard mapping, file transfer, clipboard, multi-display, game mode and AGPL-3.0 licensing.

This is unusually close to the working product concept. It must be reviewed as a serious desktop-engine/base candidate in Phase 2, not treated as a casual inspiration source.

## What is known from the public repository description

- Host platform claims include macOS and Windows.
- Phone access is described primarily as browser control; do not assume a complete native Android client.
- It describes game mode but the README does not establish full Xbox/XInput controller mapping or end-to-end physical controller rumble.
- It uses its own Rust/QUIC transport design rather than RustDesk or Sunshine/Moonlight.
- It declares AGPL-3.0.

## Phase 2 questions

1. Does its current Windows host/viewer work reliably on real hardware?
2. Is there a native Android app, or only a phone browser experience?
3. Does its game mode support real gamepad passthrough and rumble?
4. Are the code boundaries suitable for a reusable engine or should it be forked as the whole desktop foundation?
5. What is the current commit/release activity, open issue backlog and security posture?
6. What third-party code and licenses are bundled under `third_party/`?
7. Can NexaDesk add the gaming mode without coupling incompatible licenses or creating an unmaintainable fork?

## Naming decision

Keep `NexaDesk` as a working codename during private development. Use `nexadesk-personal-control` as the GitHub repository slug for now. Before public product release, review whether a distinct product name is preferable to avoid confusion with the existing repository.
