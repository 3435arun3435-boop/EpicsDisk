# Engine integration boundaries

Upstream engines are not vendored during Phase 1. Phase 2 will determine whether each engine is built as a separately managed process, integrated through a supported library boundary, or maintained as a pinned fork.

Planned candidates (no upstream source is vendored in Phase 1):
- `dollarkillerx/NexaDesk` — desktop mode candidate (Phase 2 comparison vs. RustDesk)
- RustDesk — desktop mode candidate
- RustDesk Server OSS — desktop rendezvous/relay candidate
- Sunshine (`SunshineStream/Sunshine`) — gaming host
- Moonlight Android — Android gaming client
- Moonlight Qt — macOS gaming client
- SDL (SDL3 Gamepad) — desktop controller abstraction candidate

Record exact upstream commit SHA, license, build result and patch set before integration.
