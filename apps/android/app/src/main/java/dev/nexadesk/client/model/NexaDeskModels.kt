package dev.nexadesk.client.model

enum class ClientSessionState {
    DISCONNECTED,
    DISCOVERING,
    PAIRING,
    CONNECTED,
    AUTHENTICATING,
    READY,
    STARTING_DESKTOP,
    DESKTOP_ACTIVE,
    STARTING_GAMING,
    GAMING_ACTIVE,
    RECONNECTING,
    STOPPING,
    ERROR
}

enum class EngineMode {
    GAMING,
    DESKTOP
}

enum class DeviceFormFactor {
    PHONE,
    TABLET
}

data class SessionPermissions(
    val view: Boolean = true,
    val input: Boolean = true,
    val audio: Boolean = true
)

data class StreamQualityConfig(
    val resolution: String = "1920x1080",
    val fps: Int = 60,
    val bitrateKbps: Int = 8000,
    val codec: String = "HEVC",
    val audioFxOn: Boolean = true
)

data class HostHealthSummary(
    val hostId: String,
    val displayName: String,
    val ipAddress: String,
    val sunshineReachable: Boolean,
    val wifiBand: String = "2.4 GHz",
    val networkProfile: String = "Unknown",
    val desktopAvailable: Boolean = false,
    val warning: String? = null
)

object ModePrecedenceResolver {
    fun resolve(
        formFactor: DeviceFormFactor,
        hasHardwareKeyboard: Boolean,
        hasPointer: Boolean,
        controllerConnected: Boolean,
        activeSessionMode: EngineMode?,
        savedPreference: EngineMode?,
        manualOverride: EngineMode?
    ): EngineMode {
        manualOverride?.let { return it }
        savedPreference?.let { return it }
        activeSessionMode?.let { return it }
        return when (formFactor) {
            DeviceFormFactor.PHONE ->
                if (hasHardwareKeyboard && hasPointer && !controllerConnected) EngineMode.DESKTOP else EngineMode.GAMING
            DeviceFormFactor.TABLET ->
                if (controllerConnected) EngineMode.GAMING else if (hasHardwareKeyboard && hasPointer) EngineMode.DESKTOP else EngineMode.GAMING
        }
    }
}
