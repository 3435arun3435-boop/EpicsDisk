# macOS Host Integration

Use exact macOS compatibility evidence from Phase 2. ScreenCaptureKit is the preferred native capture API; macOS 12.3 is the point from which Apple recommends ScreenCaptureKit instead of AVCaptureScreenInput. The user's consent is required for screen recording. Accessibility/Input Monitoring requirements depend on the selected engine and the operations it performs.

Sunshine's current documentation describes native system audio through Apple's Audio Tap API on macOS 14+. Gate this feature by runtime OS version and tested engine build. Gamepad virtualization may require a separate Virtual HID Broker: review license, installation and compatibility before offering it. Never install privileged components silently.
