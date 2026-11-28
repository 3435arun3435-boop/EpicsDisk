# ADR-0001: Hybrid Desktop and Gaming Engines

- **Status:** Accepted as architecture baseline; implementation subject to Phase 2 POC.
- **Date:** 2026-11-28

## Context

Desktop remote control and interactive game streaming have different technical strengths and feature expectations. Forcing both workloads into one custom protocol would duplicate mature upstream work and introduce avoidable latency and maintenance risk.

## Decision

Use two independent engines behind a NexaDesk session router:

- Selected desktop-control engine for full desktop control (evaluating RustDesk and the existing `dollarkillerx/NexaDesk` QUIC remote-desktop project in Phase 2 before final selection).
- Sunshine + Moonlight-based engine for gaming.

NexaDesk owns the unified UI, device registry, preference/detection layer, session permissions, diagnostics and engine lifecycle integration.

## Consequences

- Each engine retains its native networking/protocol behavior.
- Common UI contracts do not imply a common media transport.
- Each upstream update and license must be tracked separately.
- Native viewer integration must be tested; a separate engine window is acceptable for the first POC if it is more reliable.
- Internet routing must be designed per engine; TURN is not assumed to relay Moonlight traffic.
