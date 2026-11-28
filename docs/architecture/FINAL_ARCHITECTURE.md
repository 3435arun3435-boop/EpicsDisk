# NexaDesk — Final Architecture Baseline

## 1. Product scope

NexaDesk is a personal remote-computing ecosystem with two operating modes and two specialist streaming stacks.

- **Desktop mode:** a RustDesk-based engine or the existing `dollarkillerx/NexaDesk` QUIC remote-desktop engine, selected only after Phase 2 build, feature, integration and license comparison. Both are candidates, not completed integrations.
- **Gaming mode:** Sunshine host + Moonlight client family for low-latency game streaming and controller transport.
- **NexaDesk control plane:** device identity, pairing, trusted-device registry, permissions, session catalogue, mode selection and diagnostics. It does not proxy raw video/audio by default.

## 2. Platform matrix

| Platform | Host | Client | Default UI |
|---|---|---|---|
| Windows 11 | Yes | Optional / later | Host dashboard / desktop |
| macOS | Yes, version/capability gated | Yes | Full desktop |
| Android phone | No | Yes | Gaming first |
| Android tablet | No | Yes | Adaptive / remembered preference |

macOS gaming host, controller output and system-audio support are capability- and OS-version-dependent. They must be proven in Phase 2 before being listed as supported.

## 3. Engine separation

### Desktop engine boundary

Compare two desktop candidates: (1) RustDesk, and (2) `dollarkillerx/NexaDesk`, an existing AGPL-3.0 Rust/QUIC remote-desktop project with macOS/Windows host support and browser/mobile access described by its README. The second project is especially relevant but is not yet audited. Build each unmodified, compare the code, controller support, Windows maturity, Android client path, security model, current issue backlog, license and integration API. Select one primary desktop engine only after the Phase 2 report. If neither can be safely embedded, launch it as a separate process behind authenticated local IPC. Do not assume internals are a stable SDK.

### Gaming engine boundary

Manage Sunshine as the host engine. Use Moonlight Android and Moonlight Qt native client code as the starting point for clients. Preserve the protocol, native decoding and controller feedback path. Do not send decoded high-rate video frames through a JavaScript bridge.

### Common adapter contract

The NexaDesk session router should depend only on engine-neutral concepts:

- `EngineKind`: desktop | game-stream
- `SessionState`: idle | discovering | pairing | connecting | connected | reconnecting | disconnecting | failed
- `HostDescriptor`: device ID, display name, OS, available modes and capability summary
- `SessionPermissions`: view, input, audio, files, clipboard, gamepad, system-actions
- `StreamStats`: measured FPS, bitrate, RTT, packet loss and decoder/encoder information
- `ControllerSummary`: connected device metadata, mapping, input and feedback capabilities

Each engine adapter translates those concepts to its upstream protocol. It must not claim unsupported engine features.

## 4. High-level topology

```text
Android Client (Gaming-first / Desktop optional)      macOS Client (Desktop-first / Gaming optional)
             |                                                        |
             +---------------- NexaDesk UI / Session Router ----------+
                                      |
                       Device Registry / Pairing / Policy
                                      |
                 +--------------------+--------------------+
                 |                                         |
          Desktop adapter                            Gaming adapter
          RustDesk stack                              Moonlight stack
                 |                                         |
          Selected desktop host                       Sunshine host
                 |                                         |
          Windows / macOS host                        Windows / macOS host*
```

`*` Gaming host support on macOS must be confirmed for the chosen OS version, capture and audio implementation, virtual gamepad mechanism and controller feedback. Treat it as experimental until proven.

## 5. UI detection and routing

Detection inputs:

- OS and OS version from native platform APIs.
- Form factor and available window dimensions.
- Touch capability.
- Physical keyboard and pointer availability.
- Connected game controllers.
- Decoder/encoder capability where exposed.
- Active session engine and session mode.

Precedence:

1. User-selected manual mode.
2. Saved preference per device.
3. Current session engine/mode.
4. Device form factor and input capabilities.
5. Default platform preference.

Defaults:

- Android phone: Gaming-first.
- Android tablet: adaptive, user preference retained.
- MacBook: Desktop-first.
- Windows: Host/desktop management dashboard.

The app may suggest a mode automatically, but it must never silently start a remote session or grant permissions.

## 6. Controller system

See `../../controllers/CONTROLLER_AND_HAPTICS_SPEC.md`.

Controller support is capability-driven, with desktop SDL3 and platform-native adapters. Xbox/XInput-compatible devices are a first-class compatibility target, not the only supported controller class.

## 7. Connection architecture

Desktop mode will use the identity/rendezvous/relay design of the desktop engine selected after Phase 2 (RustDesk or the existing NexaDesk QUIC project). Gaming mode uses the native Sunshine/Moonlight networking model. A private VPN (for example, a user-managed WireGuard network) is the first remote-gaming transport option. Do not assume TURN relays Sunshine/Moonlight traffic.

The NexaDesk control plane handles pairing and metadata. It does not replace engine-level peer authentication. Engine pairing must be explicitly bound to a trusted NexaDesk device record and tested for identity-substitution risks. Keep the project branding provisional: the exact NexaDesk name is already used by an existing remote-desktop repository; the recommended new repository slug is `nexadesk-personal-control`.

## 8. Security baseline

- Explicit owner approval for pairing and each new trusted device.
- Per-device identity, revocation and session expiry.
- OS secure storage for private keys and tokens.
- Narrow session permissions, with read-only mode.
- Visible host-side active-session indicator.
- Emergency disconnect.
- No hidden remote access, keylogging, arbitrary shell, credential extraction or OS security bypass.
- File-system access only through explicitly granted folders/operations.
- Explicit clipboard synchronization toggle.
- Confirmation for shutdown/restart and other destructive actions.

## 9. Implementation rule

First build a real vertical slice for each upstream engine. Then design the NexaDesk adapter based on what the upstream code actually supports. Do not make the architecture depend on an imagined SDK or unverified feature.
