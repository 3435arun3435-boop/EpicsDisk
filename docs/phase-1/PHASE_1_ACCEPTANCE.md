# Phase 1 Acceptance Checklist

## Repository and governance

- [x] Project name and scope are documented.
- [x] Seven independent phases and exit gates are documented.
- [x] Directory scaffold exists.
- [x] Change and decision recording policy is documented.
- [x] Documentation, architecture ADRs, internal links, and secret scan audited (`2026-11-28`).
- [ ] Remote GitHub repository (`nexadesk-personal-control`) is created (blocked: `gh` CLI not installed/authenticated).
- [ ] Phase 1 commits are pushed to GitHub and verified (blocked: `gh` CLI not installed/authenticated).

## Architecture

- [x] Desktop and gaming engines are separated behind the NexaDesk session router.
- [x] Session router and common adapter boundary are documented.
- [x] Desktop and gaming network assumptions are separated.
- [x] Device detection and mode precedence are documented.
- [x] Windows/macOS/Android platform matrix is documented with unverified capabilities marked.

## Open-source compliance

- [x] Upstream URLs, HEAD commits/tags, platform claims, and root license files verified on `2026-11-28`.
- [x] No upstream source copied, vendored, or compiled into the repository.
- [x] Top-level license decision marked pending compatibility review across `AGPL-3.0`, `GPL-3.0`, `Zlib`, and optional host drivers.
- [ ] Phase 2 dependency and transitive-license inventory completed (deferred to Phase 2).

## Controllers and haptics

- [x] Xbox/XInput-compatible controller support is a first-class target.
- [x] Generic HID and PlayStation-compatible controllers are in scope where supported.
- [x] Hot-plug and device disconnect requirements are documented.
- [x] Dead-zone, calibration, and mapping profile requirements are documented.
- [x] Runtime capability detection is mandatory; phone vibration fallback is separated from physical controller rumble.
- [x] Rumble/haptics test, safety caps, and host virtual-gamepad driver constraints are documented.
- [ ] Actual controllers tested on Windows, Android, and macOS (deferred to Phases 2 and 5).

## Current acceptance outcome

**Phase 1 documentation, upstream verification, and governance audit: completed locally.**  
**Phase 1 GitHub publication: blocked (`gh` CLI not installed or authenticated on Windows host).**  
**Phase 1 final close: pending user installation/authentication of `gh`, repository push to `nexadesk-personal-control`, and final review.**
