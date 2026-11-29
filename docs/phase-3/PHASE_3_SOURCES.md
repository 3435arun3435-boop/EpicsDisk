# Phase 3 Technical Reference Sources

Verify these sources again against the selected exact upstream release during implementation.

- Microsoft Windows Graphics Capture namespace: https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture
- Microsoft GraphicsCapturePicker: https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturepicker
- Microsoft WASAPI loopback recording: https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording
- Microsoft interactive services / Session 0: https://learn.microsoft.com/en-us/windows/win32/services/interactive-services
- Apple ScreenCaptureKit: https://developer.apple.com/documentation/ScreenCaptureKit
- Apple ScreenCaptureKit macOS screen capture sample: https://developer.apple.com/documentation/screencapturekit/capturing-screen-content-in-macos
- RustDesk macOS permissions: https://rustdesk.com/docs/en/client/mac/
- Sunshine getting started: https://docs.lizardbyte.dev/projects/sunshine/latest/md_docs_2getting__started.html

Key implementation notes:
- Windows Graphics Capture system picker is available from Windows 10 version 1803, but the actual supported behavior and package/UI requirements must be tested on Windows 11 desktop.
- WASAPI loopback captures an audio rendering endpoint in shared mode; handle endpoint/device changes and report unsupported/protected content accurately.
- ScreenCaptureKit is preferred over AVCaptureScreenInput starting in macOS 12.3.
- Apple recommends the system content sharing picker and user consent for screen recording.
- Sunshine current docs report native macOS system audio through Audio Tap on macOS 14+.
- RustDesk macOS docs describe Screen Recording and Accessibility, and sometimes Input Monitoring, depending on the host/input scenario.
