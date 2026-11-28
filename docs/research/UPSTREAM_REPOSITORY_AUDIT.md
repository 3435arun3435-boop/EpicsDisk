# Upstream Repository Audit — Initial Inventory

**Audit status:** Preliminary inventory for Phase 1. Exact commit pins, build results, dependency graph, transitive licenses and code-level integration points are Phase 2 tasks.

| Project | Upstream URL | Known project license | Proposed use | Status |
|---|---|---|---|---|
| Existing NexaDesk project | https://github.com/dollarkillerx/NexaDesk | AGPL-3.0 (verify current tree and files) | Potential Rust/QUIC desktop-control base; browser/mobile and game-mode features described in upstream README | **High-priority candidate; full source/build/security audit required** |
| RustDesk | https://github.com/rustdesk/rustdesk | AGPL-3.0 (verify current tree and files) | Desktop remote-control engine | Candidate; integration POC required |
| RustDesk Server OSS | https://github.com/rustdesk/rustdesk-server | AGPL-family (verify exact component files) | Desktop rendezvous/relay infrastructure | Candidate; self-host POC required |
| Sunshine | https://github.com/LizardByte/Sunshine | GPL-3.0 (verify exact current license file) | Gaming host | Candidate; OS-specific POC required |
| Moonlight Android | https://github.com/moonlight-stream/moonlight-android | GPL-3.0 (verify exact current license file) | Android gaming client | Candidate; native integration POC required |
| Moonlight Qt | https://github.com/moonlight-stream/moonlight-qt | GPL-3.0 (verify exact current license file) | macOS gaming client | Candidate; native integration POC required |
| SDL | https://github.com/libsdl-org/SDL | zlib license (verify version and bundled dependencies) | Cross-platform gamepad discovery/input/rumble abstraction | Candidate for desktop platforms |

## Important naming and product overlap

A public repository `dollarkillerx/NexaDesk` already uses the exact NexaDesk name for a remote desktop product. Its current public README describes macOS/Windows screen capture, low-latency HEVC/H.264, QUIC transport, LAN/Tailscale/self-hosted connectivity, browser control on phones, file/clipboard sharing, multi-display and a game mode. It is therefore both a possible technical upstream and a material naming-conflict risk. The README does not establish native Android app parity, Xbox controller mapping, or end-to-end gamepad rumble. These must be verified from source and hardware.

**Decision for Phase 1:** keep “NexaDesk” as a working product codename; use the distinct GitHub slug `nexadesk-personal-control` unless the owner chooses a different name. Revisit public product branding before a public release.

## Phase 2 audit requirements

For every upstream project:

1. Record exact repository URL, default branch, release/tag and commit SHA.
2. Inspect root license and all nested license/notice files.
3. Inspect third-party libraries and bundled binaries.
4. Confirm target OS support using current official build instructions.
5. Build unmodified upstream before forking.
6. Record required SDKs, drivers, privileged helpers and signing requirements.
7. Test actual features on real hardware.
8. Identify whether integration should be process/IPC, library, source fork or native client fork.
9. Document security boundary and update/patch strategy.
10. Update `compliance/` with SPDX or equivalent inventory and SBOM inputs.

## Initial references

- Existing NexaDesk project: https://github.com/dollarkillerx/NexaDesk
- RustDesk: https://github.com/rustdesk/rustdesk
- RustDesk Server: https://github.com/rustdesk/rustdesk-server
- Sunshine: https://github.com/LizardByte/Sunshine
- Moonlight Android: https://github.com/moonlight-stream/moonlight-android
- Moonlight Qt: https://github.com/moonlight-stream/moonlight-qt
- SDL3 Gamepad API: https://github.com/libsdl-org/SDL/blob/main/include/SDL3/SDL_gamepad.h
- Android Game Controller input: https://developer.android.com/games/sdk/game-controller/controller-input
- Apple GameController: https://developer.apple.com/documentation/gamecontroller
- Apple GameController: https://developer.apple.com/documentation/gamecontroller

Do not rely on README claims alone. Verify platform requirements against the current source and build pipeline.
