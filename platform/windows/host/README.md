# Windows Host Integration

Phase 3 target: Windows 11 x64.

Use the Phase 2-selected engine(s) as the initial source of truth. Prefer managed user-session processes and an explicit Host Manager over rewriting capture/transport. Only add a native Windows Graphics Capture/D3D11 or WASAPI adapter when Phase 2 evidence establishes a gap.

Windows Graphics Capture exposes display/window capture through a system selection flow. WASAPI loopback captures the shared-mode audio rendering endpoint. A Windows service runs in Session 0; the default desktop host must not rely on an interactive service.

No privileged service, virtual-HID driver, firewall rule or startup task may be installed without explicit approval.
