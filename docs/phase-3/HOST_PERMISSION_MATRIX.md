# Phase 3 — Host Permission Matrix

## Windows 11

| Capability | Permission/condition | NexaDesk behavior | Must not do |
|---|---|---|---|
| Screen capture | User-selected capture source/OS support, depending on selected engine | Explain capture target and report engine status | Capture without approved session/consent |
| Audio loopback | Selected engine/device support | Detect endpoint and report failures | Claim audio works without samples |
| Keyboard/mouse | User-session input APIs and integrity boundaries | Report unsupported elevated/protected targets | Bypass UIPI or secure desktop |
| Virtual gamepad | Exact upstream backend/driver support | Show backend, license and install state | Silently install drivers |
| Startup at login | User opt-in | Offer explicit toggle | Enable without consent |

Windows services execute in Session 0; desktop interaction must not depend on a service UI. Default host should run in the logged-in user's session. Optional privileged helpers require a separate design and explicit approval.

## macOS

| Capability | Permission/condition | NexaDesk behavior | Must not do |
|---|---|---|---|
| Screen capture | Screen Recording/TCC; ScreenCaptureKit | Detect state, guide user to System Settings, recheck | Manipulate TCC database |
| Keyboard/mouse input | Accessibility; engine may need Input Monitoring | Guide and recheck | Bypass TCC |
| Microphone | Microphone permission | Request only when microphone is selected | Treat microphone permission as system-audio permission |
| System audio | Engine and OS-version support; Sunshine current docs describe Audio Tap on macOS 14+ | Feature-gate by OS + engine | Claim support on older OS without test |
| Local network | OS local network permission and firewall configuration | Explain when engine requires it | Open firewall rules without approval |
| Virtual gamepad | May require Virtual HID Broker; exact release/license must be checked | Show capability and license; offer optional setup instructions | Bundle/install unapproved privileged components |
| Startup helper | Login item/launch agent rules and user approval | Off by default | Install hidden launch daemon |

ScreenCaptureKit is Apple's recommended modern screen capture framework. Use the platform's consent flow and restart/recheck behavior where required by the selected engine.
