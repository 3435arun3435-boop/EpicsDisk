// NexaDesk macOS Native Bridge (`platform/macos/NexaDeskMacBridge.swift`)
// Compile & run ONLY on macOS 13+/15+ with Xcode SDK (no Windows-only APIs).
// Current Status: Source-level capability adapter; Apple hardware validation BLOCKED (unavailable).

#if os(macOS)
import Foundation
import CoreGraphics
import ApplicationServices
import GameController

public struct MacOsCapabilitySnapshot: Codable {
    public let osVersion: String
    public let screenCapturePermission: Bool
    public let accessibilityPermission: Bool
    public let connectedGameControllers: [String]
}

public enum NexaDeskMacBridge {
    public static func probeCapabilities() -> MacOsCapabilitySnapshot {
        let ver = ProcessInfo.processInfo.operatingSystemVersionString
        let screenOk = CGPreflightScreenCaptureAccess()
        let axOk = AXIsProcessTrusted()
        let pads = GCController.controllers().map { controller in
            let vendor = controller.vendorName ?? "Apple-Recognized Gamepad"
            let haptics = controller.haptics != nil ? "haptics=available" : "haptics=unavailable"
            return "\(vendor) (\(haptics))"
        }
        return MacOsCapabilitySnapshot(
            osVersion: ver,
            screenCapturePermission: screenOk,
            accessibilityPermission: axOk,
            connectedGameControllers: pads
        )
    }
}
#endif
