# Phase 2 Engine Compatibility & POC Matrix

Use this file as the evidence ledger. Replace `TBD` only with verified data.

## Repository candidates

| Candidate | Repository | Intended role | Tested release/tag | Commit SHA | Exact license | Clean build | Runtime POC | Decision |
|---|---|---|---|---|---|---|---|---|
| Existing NexaDesk | https://github.com/dollarkillerx/NexaDesk | Desktop control candidate / name collision | TBD | TBD | Verify current LICENSE | TBD | TBD | TBD |
| RustDesk | https://github.com/rustdesk/rustdesk | Desktop control candidate | TBD | TBD | Verify current LICENSE | TBD | TBD | TBD |
| RustDesk Server OSS | https://github.com/rustdesk/rustdesk-server | Desktop ID/relay infrastructure | TBD | TBD | Verify per component | TBD | TBD | TBD |
| Sunshine | https://github.com/LizardByte/Sunshine | Gaming host | TBD | TBD | Verify current LICENSE | TBD | TBD | TBD |
| Moonlight Android | https://github.com/moonlight-stream/moonlight-android | Android gaming client | TBD | TBD | Verify current LICENSE | TBD | TBD | TBD |
| Moonlight Qt | https://github.com/moonlight-stream/moonlight-qt | Desktop/macOS gaming client | TBD | TBD | Verify current LICENSE | TBD | TBD | TBD |
| SDL | https://github.com/libsdl-org/SDL | Controller discovery/input/rumble abstraction | TBD | TBD | Verify SDL license + bundled deps | TBD | TBD | TBD |

## Host/client POC matrix

Legend: `PASS` = real test evidence; `FAIL` = attempted and failed; `BLOCKED` = missing dependency/permission/hardware; `NOT RUN` = not attempted. Never use PASS for a simulated test.

| Host | Client | Mode / engine | Build status | Real stream | Input | Audio | Controller | Rumble | Result / evidence |
|---|---|---|---|---|---|---|---|---|---|
| Windows 11 | Android | Gaming / Sunshine + Moonlight | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| Windows 11 | Android | Desktop / RustDesk | TBD | TBD | TBD | TBD | N/A or TBD | N/A | TBD |
| Windows 11 | macOS | Desktop / RustDesk | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| Windows 11 | macOS | Gaming / Sunshine + Moonlight Qt | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| macOS supported version | Android | Desktop / RustDesk | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| macOS supported version | Android | Gaming / Sunshine + Moonlight | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| macOS supported version | macOS | Desktop / RustDesk | TBD | TBD | TBD | TBD | TBD | TBD | TBD |
| macOS supported version | macOS | Gaming / Sunshine + Moonlight Qt | TBD | TBD | TBD | TBD | TBD | TBD | TBD |

## Comparison criteria

Score 0–5 only after evidence exists; use `N/A` where not applicable.

| Criterion | Existing NexaDesk | RustDesk | Sunshine + Moonlight |
|---|---:|---:|---:|
| Windows host maturity | TBD | TBD | TBD |
| macOS host maturity | TBD | TBD | TBD |
| Android client maturity | TBD | TBD | TBD |
| macOS client maturity | TBD | TBD | TBD |
| Desktop control completeness | TBD | TBD | N/A / TBD |
| Gaming latency/quality | TBD | TBD | TBD |
| File transfer / clipboard | TBD | TBD | TBD |
| Gamepad passthrough | TBD | TBD | TBD |
| Rumble feedback | TBD | TBD | TBD |
| Self-hosted connectivity | TBD | TBD | TBD |
| Integration boundary quality | TBD | TBD | TBD |
| License / dependency compliance | TBD | TBD | TBD |
| Build reproducibility | TBD | TBD | TBD |
| Maintenance/update burden | TBD | TBD | TBD |

## Decision rule

- Prefer proven end-to-end behavior over repository popularity.
- Prefer maintained, reproducible, secure and license-compatible options.
- Keep Desktop Mode and Gaming Mode engines separate if that is the simplest reliable design.
- Do not select a paid or end-of-life host driver as a mandatory part of the open-source baseline.
- Explicitly document platform limitations.
