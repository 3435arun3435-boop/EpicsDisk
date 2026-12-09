package dev.nexadesk.client.wan

import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.net.VpnService
import dev.nexadesk.client.discovery.HostAddressValidation
import dev.nexadesk.client.discovery.HostAddressValidator
import dev.nexadesk.client.model.StreamQualityConfig
import dev.nexadesk.client.protocol.SunshineAppEntry
import kotlin.math.roundToInt

enum class StreamingTransportMode(val label: String) {
    USB_WIRED("Local USB Streaming"),
    LOCAL_WIFI("Local Wi-Fi Streaming"),
    SECURE_WAN_INTERNET("Remote Internet Streaming");

    fun worksOfflineWithoutInternet(): Boolean =
        this == USB_WIRED || this == LOCAL_WIFI
}

enum class WanProfilePreset(
    val wireName: String,
    val label: String,
    val resolution: String,
    val fps: Int,
    val bitrateKbps: Int
) {
    MOBILE_SAVER("mobile_saver", "Mobile Saver", "1280x720", 30, 3_000),
    BALANCED("balanced", "Balanced", "1280x720", 60, 5_000),
    HIGH_QUALITY("high_quality", "High Quality", "1920x1080", 60, 10_000),
    CUSTOM("custom", "Custom", "1280x720", 60, 5_000);

    fun toStreamQualityConfig(audioFxOn: Boolean = true): StreamQualityConfig =
        StreamQualityConfig(
            resolution = resolution,
            fps = fps,
            bitrateKbps = bitrateKbps,
            codec = "HEVC",
            audioFxOn = audioFxOn
        )
}

enum class WanRouteType(val wireName: String) {
    DIRECT_PEER_TO_PEER("direct_peer_to_peer"),
    PEER_RELAY("peer_relay"),
    ENCRYPTED_RELAY("encrypted_relay"),
    UNREACHABLE("unreachable")
}

enum class WanTunnelState {
    DISABLED,
    PREPARING,
    WAITING_FOR_AUTHORIZATION,
    CONNECTING,
    CONNECTED_DIRECT,
    CONNECTED_RELAYED,
    RECONNECTING,
    INSUFFICIENT_QUALITY,
    DISCONNECTED,
    ERROR;

    fun statusMessage(): String = when (this) {
        DISABLED -> "Remote Internet access disabled (enable on Windows Host & grant VPN overlay)."
        PREPARING -> "Host is online."
        WAITING_FOR_AUTHORIZATION -> "Waiting for device authorization."
        CONNECTING -> "Establishing secure WireGuard/Tailscale connection."
        CONNECTED_DIRECT -> "Direct connection established."
        CONNECTED_RELAYED -> "Relay connection in use."
        RECONNECTING -> "Reconnecting secure WAN session."
        INSUFFICIENT_QUALITY -> "Network quality is insufficient."
        DISCONNECTED -> "Streaming stopped safely."
        ERROR -> "Encrypted WAN route unreachable."
    }
}

data class AndroidOverlayReadiness(
    val vpnPermissionGranted: Boolean = false,
    val overlayInterfaceActive: Boolean = false,
    val isMeteredMobileData: Boolean = false,
    val clientInternetAvailable: Boolean = false,
    val providerNote: String = "Passive VPN check only — encrypted WireGuard/Tailscale tunnel not yet active."
)

data class WanSessionState(
    val transportMode: StreamingTransportMode = StreamingTransportMode.LOCAL_WIFI,
    val profilePreset: WanProfilePreset = WanProfilePreset.BALANCED,
    val tunnelState: WanTunnelState = WanTunnelState.DISABLED,
    val routeType: WanRouteType = WanRouteType.UNREACHABLE,
    val hostOverlayIp: String = "",
    val peerPublicKey: String = "",
    val peerIdentityVerified: Boolean = false,
    val hostOnline: Boolean = false,
    val remoteAccessAuthorized: Boolean = false,
    val currentBitrateKbps: Int = WanProfilePreset.BALANCED.bitrateKbps,
    val maxMobileBitrateKbps: Int = 8_000,
    val mobileDataCapGb: Double = 2.5,
    val estimatedSessionGb: Double = 0.0,
    val lastRttMs: Double? = null,
    val jitterMs: Double? = null,
    val packetLossPct: Double? = null,
    val sessionDurationSecs: Long = 0L,
    val statusMessage: String = WanTunnelState.DISABLED.statusMessage(),
    val dataCapWarning: String? = null,
    val overlayReadiness: AndroidOverlayReadiness = AndroidOverlayReadiness()
)

data class WanAdaptationDecision(
    val nextPreset: WanProfilePreset,
    val nextBitrateKbps: Int,
    val steppedDown: Boolean,
    val reason: String,
    val capWarning: String?
)

/**
 * Pure Kotlin WAN policy, mobile-data estimator (`Mbps * 0.45`), adaptive stepdown,
 * and Android VPN readiness helper. Preserves USB Wired and offline Local Wi-Fi untouched.
 */
object WanRemoteManager {
    fun estimatedGbPerHour(bitrateKbps: Int): Double {
        if (bitrateKbps <= 0) return 0.0
        val raw = (bitrateKbps / 1000.0) * 0.45
        return (raw * 1000.0).roundToInt() / 1000.0
    }

    fun estimatedSessionGb(bitrateKbps: Int, elapsedSecs: Long): Double {
        if (elapsedSecs <= 0L || bitrateKbps <= 0) return 0.0
        val raw = estimatedGbPerHour(bitrateKbps) * (elapsedSecs / 3600.0)
        return (raw * 1000.0).roundToInt() / 1000.0
    }

    fun validateOverlayIp(rawIp: String): HostAddressValidation {
        val v = HostAddressValidator.validate(rawIp)
        return when (v) {
            is HostAddressValidation.Invalid -> v
            is HostAddressValidation.Valid -> {
                if (v.isTrustedVpnCgnat) v
                else HostAddressValidation.Invalid(
                    "Remote Internet (WAN) mode requires a private encrypted overlay address (100.64.0.0/10 or fd00::/8 ULA), never raw public/LAN IP '${v.normalizedIp}'."
                )
            }
        }
    }

    fun isValidPeerPublicKey(rawKey: String?): Boolean {
        val t = rawKey?.trim().orEmpty()
        if (t.length < 16 || t.any { it.isWhitespace() }) return false
        return if (t.startsWith("nodekey:")) {
            val hex = t.removePrefix("nodekey:")
            hex.length >= 16 && hex.all { it in '0'..'9' || it in 'a'..'f' || it in 'A'..'F' }
        } else {
            t.length >= 20 && t.all { it.isLetterOrDigit() || it in listOf('+', '/', '=', ':', '-', '_') }
        }
    }

    fun resolveDesktopAppEntry(apps: List<SunshineAppEntry>): SunshineAppEntry? =
        apps.firstOrNull { it.title.equals("Desktop", ignoreCase = true) }
            ?: apps.firstOrNull { it.title.contains("desktop", ignoreCase = true) }

    fun evaluateAdaptation(
        currentPreset: WanProfilePreset,
        currentBitrateKbps: Int,
        maxMobileBitrateKbps: Int,
        onMobileData: Boolean,
        mobileDataCapGb: Double,
        consumedGb: Double,
        jitterMs: Double?,
        packetLossPct: Double?,
        availableDownloadMbps: Double?
    ): WanAdaptationDecision {
        var nextPreset = currentPreset
        var nextBitrate = currentBitrateKbps.coerceIn(1_500, 30_000)
        var steppedDown = false
        val reasons = mutableListOf<String>()

        // Never silently push an unlimited high bitrate over metered mobile data
        if (onMobileData && nextBitrate > maxMobileBitrateKbps) {
            nextBitrate = maxMobileBitrateKbps.coerceAtLeast(1_500)
            steppedDown = true
            reasons.add("Capped bitrate to $nextBitrate kbps for mobile data protection")
        }

        val badLoss = packetLossPct != null && packetLossPct >= 2.0
        val badJitter = jitterMs != null && jitterMs >= 25.0
        val tightBw = availableDownloadMbps != null &&
            availableDownloadMbps > 0.0 &&
            (nextBitrate / 1000.0) > availableDownloadMbps * 0.78

        if (badLoss || badJitter || tightBw) {
            when (nextPreset) {
                WanProfilePreset.HIGH_QUALITY -> {
                    nextPreset = WanProfilePreset.BALANCED
                    nextBitrate = WanProfilePreset.BALANCED.bitrateKbps.coerceAtMost(maxMobileBitrateKbps)
                    steppedDown = true
                    reasons.add("Stepped down 1080p60 -> 720p60 (${nextBitrate / 1000} Mbps) for stability")
                }
                WanProfilePreset.BALANCED, WanProfilePreset.CUSTOM -> {
                    nextPreset = WanProfilePreset.MOBILE_SAVER
                    nextBitrate = WanProfilePreset.MOBILE_SAVER.bitrateKbps.coerceAtMost(maxMobileBitrateKbps)
                    steppedDown = true
                    reasons.add("Stepped down to Mobile Saver 720p30 (${nextBitrate / 1000} Mbps)")
                }
                WanProfilePreset.MOBILE_SAVER -> {
                    if (nextBitrate > 1_800) {
                        nextBitrate = (nextBitrate * 3 / 4).coerceAtLeast(1_500)
                        steppedDown = true
                        reasons.add("Lowered Mobile Saver bitrate to $nextBitrate kbps")
                    }
                }
            }
        }

        val capWarning = if (mobileDataCapGb > 0.0) {
            when {
                consumedGb >= mobileDataCapGb ->
                    "Mobile data session limit reached (%.2f / %.2f GB). Consider disconnecting or using Wi-Fi.".format(consumedGb, mobileDataCapGb)
                consumedGb >= mobileDataCapGb * 0.80 ->
                    "Approaching mobile data limit (%.2f / %.2f GB).".format(consumedGb, mobileDataCapGb)
                else -> null
            }
        } else {
            null
        }

        return WanAdaptationDecision(
            nextPreset = nextPreset,
            nextBitrateKbps = nextBitrate,
            steppedDown = steppedDown,
            reason = if (reasons.isEmpty()) "WAN profile stable within measured network bounds" else reasons.joinToString("; "),
            capWarning = capWarning
        )
    }

    /**
     * Read-only Android OS probe checking VPN permission status and active Transport/Cellular/Wi-Fi state.
     * Never auto-requests system VPN permissions or modifies connectivity settings.
     */
    fun probeAndroidOverlayReadiness(context: Context): AndroidOverlayReadiness {
        val vpnNeedsConsent = runCatching { VpnService.prepare(context) != null }.getOrElse { true }
        val cm = context.getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager
        val activeNet = cm?.activeNetwork
        val caps = activeNet?.let { cm.getNetworkCapabilities(it) }
        val internet = caps?.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) == true
        val vpnActive = caps?.hasTransport(NetworkCapabilities.TRANSPORT_VPN) == true
        val cellular = caps?.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR) == true
        val note = when {
            !internet -> "No Internet network detected on Android device."
            vpnActive -> "Active VPN / WireGuard overlay transport detected."
            !vpnNeedsConsent -> "VPN consent available; start your Tailscale/WireGuard overlay client to connect WAN."
            else -> "Android VPN permission not granted yet; grant VPN consent inside your overlay provider before WAN streaming."
        }
        return AndroidOverlayReadiness(
            vpnPermissionGranted = !vpnNeedsConsent || vpnActive,
            overlayInterfaceActive = vpnActive,
            isMeteredMobileData = cellular,
            clientInternetAvailable = internet,
            providerNote = note
        )
    }
}
