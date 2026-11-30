package dev.nexadesk.client.discovery

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo

enum class DiscoverySource {
    NSD_MDNS,
    MANUAL_IP,
    TRUSTED_VPN
}

data class DiscoveredHost(
    val hostId: String,
    val displayName: String,
    val ipAddress: String,
    val port: Int,
    val source: DiscoverySource,
    val hostFingerprintSha256: String,
    val diagnostic: String? = null
)

sealed class HostAddressValidation {
    data class Valid(val normalizedIp: String, val isTrustedVpnCgnat: Boolean) : HostAddressValidation()
    data class Invalid(val reason: String) : HostAddressValidation()
}

object HostAddressValidator {
    private val ipv4Regex = Regex("""^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$""")

    fun validate(rawIp: String, allowApprovedPublic: Boolean = false): HostAddressValidation {
        val trimmed = rawIp.trim()
        if (trimmed.isEmpty()) return HostAddressValidation.Invalid("Host IP cannot be empty.")
        val match = ipv4Regex.matchEntire(trimmed)
            ?: return HostAddressValidation.Invalid("Invalid IPv4 format: '$trimmed'.")
        val octets = match.groupValues.drop(1).map { it.toIntOrNull() ?: -1 }
        if (octets.any { it < 0 || it > 255 }) {
            return HostAddressValidation.Invalid("IPv4 octet out of range [0..255].")
        }
        if (octets.all { it == 0 }) {
            return HostAddressValidation.Invalid("Wildcard 0.0.0.0 is disallowed.")
        }
        if (octets[0] == 127) {
            return HostAddressValidation.Invalid("Loopback 127.x.x.x does not reach the Windows host.")
        }
        val isRfc1918 = octets[0] == 10 ||
            (octets[0] == 172 && octets[1] in 16..31) ||
            (octets[0] == 192 && octets[1] == 168)
        val isCgnatVpn = octets[0] == 100 && octets[1] in 64..127
        if (isRfc1918 || isCgnatVpn) {
            return HostAddressValidation.Valid(trimmed, isCgnatVpn)
        }
        if (allowApprovedPublic) {
            return HostAddressValidation.Valid(trimmed, false)
        }
        return HostAddressValidation.Invalid(
            "Public IP '$trimmed' blocked unless explicitly approved via trusted VPN/relay policy."
        )
    }
}

/**
 * Wraps Android `NsdManager` (`_nvstream._tcp.`) without leaking discovery listeners across lifecycle events.
 */
class AndroidNsdHostBrowser(
    context: Context,
    private val onHostResolved: (DiscoveredHost) -> Unit,
    private val onDiscoveryDiagnostic: (String) -> Unit
) {
    private val nsdManager = context.getSystemService(Context.NSD_SERVICE) as? NsdManager
    private var listener: NsdManager.DiscoveryListener? = null

    fun startDiscovery() {
        val mgr = nsdManager ?: run {
            onDiscoveryDiagnostic("NsdManager unavailable on this Android runtime.")
            return
        }
        stopDiscovery()
        val discListener = object : NsdManager.DiscoveryListener {
            override fun onDiscoveryStarted(regType: String) {
                onDiscoveryDiagnostic("Scanning LAN for Sunshine/NexaDesk hosts ($regType)...")
            }

            override fun onServiceFound(serviceInfo: NsdServiceInfo) {
                @Suppress("DEPRECATION")
                mgr.resolveService(serviceInfo, object : NsdManager.ResolveListener {
                    override fun onResolveFailed(info: NsdServiceInfo, errorCode: Int) {
                        onDiscoveryDiagnostic("Resolve failed for ${info.serviceName} (code=$errorCode)")
                    }

                    override fun onServiceResolved(info: NsdServiceInfo) {
                        @Suppress("DEPRECATION")
                        val hostAddr = info.host?.hostAddress ?: return
                        if (HostAddressValidator.validate(hostAddr) is HostAddressValidation.Valid) {
                            onHostResolved(
                                DiscoveredHost(
                                    hostId = info.serviceName,
                                    displayName = info.serviceName,
                                    ipAddress = hostAddr,
                                    port = info.port.takeIf { it > 0 } ?: 47989,
                                    source = DiscoverySource.NSD_MDNS,
                                    hostFingerprintSha256 = "unverified-until-pair"
                                )
                            )
                        }
                    }
                })
            }

            override fun onServiceLost(serviceInfo: NsdServiceInfo) {
                onDiscoveryDiagnostic("Host lost from LAN mDNS: ${serviceInfo.serviceName}")
            }

            override fun onDiscoveryStopped(serviceType: String) {}
            override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {
                onDiscoveryDiagnostic("LAN discovery start failed (code=$errorCode). Check Wi-Fi connection.")
                stopDiscovery()
            }

            override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {
                stopDiscovery()
            }
        }
        listener = discListener
        mgr.discoverServices("_nvstream._tcp.", NsdManager.PROTOCOL_DNS_SD, discListener)
    }

    fun stopDiscovery() {
        val active = listener ?: return
        listener = null
        try {
            nsdManager?.stopServiceDiscovery(active)
        } catch (_: IllegalArgumentException) {
        }
    }
}
