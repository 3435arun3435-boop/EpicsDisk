package dev.nexadesk.client.discovery

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Handler
import android.os.Looper
import java.net.Inet6Address
import java.net.InetAddress

enum class DiscoverySource {
    NSD_MDNS,
    MANUAL_IP,
    TRUSTED_VPN,
    SAVED_VAULT
}

enum class HostOnlineState {
    UNKNOWN,
    PROBING,
    ONLINE,
    OFFLINE
}

data class DiscoveredHost(
    val hostId: String,
    val uniqueId: String = "",
    val displayName: String,
    val ipAddress: String,
    val port: Int = 47989,
    val httpsPort: Int = 47984,
    val source: DiscoverySource,
    val hostFingerprintSha256: String,
    val onlineState: HostOnlineState = HostOnlineState.UNKNOWN,
    val lastLatencyMs: Long? = null,
    val isPaired: Boolean = false,
    val serverState: String = "",
    val currentGameId: Int = 0,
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

        if (trimmed.contains(':')) {
            val bare = trimmed.removePrefix("[").removeSuffix("]")
            if (!Regex("^[0-9a-fA-F:]+$").matches(bare)) {
                return HostAddressValidation.Invalid("Invalid IPv6 literal: '$trimmed'.")
            }
            val parsed = runCatching { InetAddress.getByName(bare) as? Inet6Address }.getOrNull()
                ?: return HostAddressValidation.Invalid("Malformed IPv6 address: '$trimmed'.")
            val bytes = parsed.address
            val firstByte = bytes[0].toInt() and 0xFF
            if (parsed.isAnyLocalAddress || parsed.isLoopbackAddress || parsed.isMulticastAddress || parsed.isLinkLocalAddress) {
                return HostAddressValidation.Invalid("Loopback, link-local, or multicast IPv6 '$bare' cannot target remote host.")
            }
            val isOverlayUla = firstByte == 0xFD
            if (isOverlayUla) {
                return HostAddressValidation.Valid(bare.lowercase(), true)
            }
            if (allowApprovedPublic) {
                return HostAddressValidation.Valid(bare.lowercase(), false)
            }
            return HostAddressValidation.Invalid(
                "Public IPv6 '$bare' blocked unless using encrypted WireGuard/Tailscale overlay (fd00::/8) or explicit approval."
            )
        }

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

    /**
     * Merges a newly discovered or probed host without creating duplicate IP or uniqueId rows
     * (and cleans up any orphaned placeholder rows when a host's uniqueId resolves at a new IP),
     * preserving existing paired SHA-256 fingerprints rather than downgrading them.
     */
    fun mergeHostList(existing: List<DiscoveredHost>, incoming: DiscoveredHost): List<DiscoveredHost> {
        val matchingIndices = existing.indices.filter { idx ->
            val item = existing[idx]
            (incoming.uniqueId.isNotBlank() && item.uniqueId == incoming.uniqueId) ||
                item.ipAddress == incoming.ipAddress
        }
        if (matchingIndices.isEmpty()) return existing + incoming

        // Prefer a paired / uniqueId-bearing entry as the primary record to preserve vault metadata.
        val primaryIdx = matchingIndices.firstOrNull { existing[it].uniqueId.isNotBlank() || existing[it].isPaired }
            ?: matchingIndices.first()
        val prev = existing[primaryIdx]
        val hasNsdMatch = matchingIndices.any { existing[it].source == DiscoverySource.NSD_MDNS }

        val preservedFp = if (incoming.hostFingerprintSha256.startsWith("unverified") ||
            incoming.hostFingerprintSha256 == "pending-tls-pair"
        ) {
            prev.hostFingerprintSha256
        } else {
            incoming.hostFingerprintSha256
        }
        val mergedSource = when {
            prev.source == DiscoverySource.SAVED_VAULT -> prev.source
            hasNsdMatch && incoming.source == DiscoverySource.MANUAL_IP -> DiscoverySource.NSD_MDNS
            else -> incoming.source
        }
        val merged = prev.copy(
            hostId = incoming.hostId.ifBlank { prev.hostId },
            uniqueId = incoming.uniqueId.ifBlank { prev.uniqueId },
            displayName = incoming.displayName.ifBlank { prev.displayName },
            ipAddress = incoming.ipAddress,
            port = incoming.port,
            httpsPort = incoming.httpsPort,
            source = mergedSource,
            hostFingerprintSha256 = preservedFp,
            onlineState = if (incoming.onlineState == HostOnlineState.UNKNOWN) prev.onlineState else incoming.onlineState,
            lastLatencyMs = incoming.lastLatencyMs ?: prev.lastLatencyMs,
            isPaired = prev.isPaired || incoming.isPaired,
            serverState = incoming.serverState.ifBlank { prev.serverState },
            currentGameId = if (incoming.onlineState == HostOnlineState.ONLINE) incoming.currentGameId else prev.currentGameId,
            diagnostic = incoming.diagnostic ?: prev.diagnostic
        )
        val duplicateSet = matchingIndices.toSet()
        val out = mutableListOf<DiscoveredHost>()
        existing.forEachIndexed { idx, host ->
            if (idx == primaryIdx) {
                out.add(merged)
            } else if (idx !in duplicateSet) {
                out.add(host)
            }
        }
        return out
    }
}

/**
 * Wraps Android `NsdManager` (`_nvstream._tcp.`) with automatic timeout, duplicate suppression,
 * and lifecycle cleanup.
 */
class AndroidNsdHostBrowser(
    context: Context,
    private val onHostResolved: (DiscoveredHost) -> Unit,
    private val onDiscoveryDiagnostic: (String) -> Unit,
    private val onDiscoveryTimeout: () -> Unit = {}
) {
    private val nsdManager = context.getSystemService(Context.NSD_SERVICE) as? NsdManager
    private val mainHandler = Handler(Looper.getMainLooper())
    private var listener: NsdManager.DiscoveryListener? = null
    private val seenKeys = linkedSetOf<String>()
    private val resolveLock = Any()
    private val pendingResolves = ArrayDeque<NsdServiceInfo>()
    private var resolveInFlight = false

    private val timeoutRunnable = Runnable {
        stopDiscovery()
        onDiscoveryDiagnostic("LAN mDNS scan finished (15s window). Tap Scan again or enter Host IP manually.")
        onDiscoveryTimeout()
    }

    private fun enqueueResolve(mgr: NsdManager, serviceInfo: NsdServiceInfo) {
        val nextToResolve = synchronized(resolveLock) {
            pendingResolves.addLast(serviceInfo)
            if (resolveInFlight) return
            resolveInFlight = true
            pendingResolves.removeFirstOrNull()
        } ?: return
        resolveNext(mgr, nextToResolve)
    }

    private fun resolveNext(mgr: NsdManager, serviceInfo: NsdServiceInfo) {
        @Suppress("DEPRECATION")
        mgr.resolveService(serviceInfo, object : NsdManager.ResolveListener {
            private fun pumpQueue() {
                val next = synchronized(resolveLock) {
                    val item = pendingResolves.removeFirstOrNull()
                    if (item == null) {
                        resolveInFlight = false
                    }
                    item
                }
                if (next != null) {
                    resolveNext(mgr, next)
                }
            }

            override fun onResolveFailed(info: NsdServiceInfo, errorCode: Int) {
                onDiscoveryDiagnostic("Resolve failed for ${info.serviceName} (code=$errorCode)")
                pumpQueue()
            }

            override fun onServiceResolved(info: NsdServiceInfo) {
                @Suppress("DEPRECATION")
                val hostAddr = info.host?.hostAddress
                if (hostAddr != null && HostAddressValidator.validate(hostAddr) is HostAddressValidation.Valid) {
                    val key = "$hostAddr:${info.port}"
                    if (seenKeys.add(key)) {
                        onHostResolved(
                            DiscoveredHost(
                                hostId = "nsd-${info.serviceName}-$hostAddr",
                                displayName = info.serviceName,
                                ipAddress = hostAddr,
                                port = info.port.takeIf { it > 0 } ?: 47989,
                                source = DiscoverySource.NSD_MDNS,
                                hostFingerprintSha256 = "unverified-until-probe",
                                onlineState = HostOnlineState.PROBING
                            )
                        )
                    }
                }
                pumpQueue()
            }
        })
    }

    fun startDiscovery(timeoutMs: Long = 15_000L) {
        val mgr = nsdManager ?: run {
            onDiscoveryDiagnostic("NsdManager unavailable on this Android runtime.")
            onDiscoveryTimeout()
            return
        }
        stopDiscovery()
        seenKeys.clear()
        val discListener = object : NsdManager.DiscoveryListener {
            override fun onDiscoveryStarted(regType: String) {
                onDiscoveryDiagnostic("Scanning LAN for Sunshine/NexaDesk hosts ($regType)...")
            }

            override fun onServiceFound(serviceInfo: NsdServiceInfo) {
                enqueueResolve(mgr, serviceInfo)
            }

            override fun onServiceLost(serviceInfo: NsdServiceInfo) {
                onDiscoveryDiagnostic("Host lost from LAN mDNS: ${serviceInfo.serviceName}")
            }

            override fun onDiscoveryStopped(serviceType: String) {}
            override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {
                onDiscoveryDiagnostic("LAN discovery start failed (code=$errorCode). Check Wi-Fi connection.")
                stopDiscovery()
                onDiscoveryTimeout()
            }

            override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {
                stopDiscovery()
            }
        }
        listener = discListener
        mainHandler.postDelayed(timeoutRunnable, timeoutMs)
        mgr.discoverServices("_nvstream._tcp.", NsdManager.PROTOCOL_DNS_SD, discListener)
    }

    fun stopDiscovery() {
        mainHandler.removeCallbacks(timeoutRunnable)
        synchronized(resolveLock) {
            pendingResolves.clear()
            resolveInFlight = false
        }
        val active = listener ?: return
        listener = null
        try {
            nsdManager?.stopServiceDiscovery(active)
        } catch (_: IllegalArgumentException) {
        }
    }
}
