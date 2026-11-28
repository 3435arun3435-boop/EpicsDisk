# Engine integration boundaries

Upstream engines are not vendored during Phase 1. Phase 2 will determine whether each engine is built as a separately managed process, integrated through a supported library boundary, or maintained as a pinned fork.

Planned candidates:
- RustDesk — desktop mode
- Sunshine — gaming host
- Moonlight Android — Android gaming client
- Moonlight Qt — macOS gaming client

Record exact upstream commit SHA, license, build result and patch set before integration.
