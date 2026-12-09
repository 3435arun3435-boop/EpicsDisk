package dev.nexadesk.client.session

import dev.nexadesk.client.controller.AndroidControllerInfo
import dev.nexadesk.client.discovery.DiscoveredHost
import dev.nexadesk.client.discovery.DiscoverySource
import dev.nexadesk.client.discovery.HostAddressValidation
import dev.nexadesk.client.discovery.HostAddressValidator
import dev.nexadesk.client.discovery.HostOnlineState
import dev.nexadesk.client.model.ClientSessionState
import dev.nexadesk.client.model.EngineMode
import dev.nexadesk.client.model.SessionEvent
import dev.nexadesk.client.model.SessionPermissions
import dev.nexadesk.client.model.SessionStateMachine
import dev.nexadesk.client.model.StreamQualityConfig
import dev.nexadesk.client.protocol.ControlPlaneApiClient
import dev.nexadesk.client.protocol.ControlPlaneConnectionState
import dev.nexadesk.client.protocol.ControlPlaneDevicePermissions
import dev.nexadesk.client.protocol.ControlPlaneEndpointConfig
import dev.nexadesk.client.protocol.ControlPlaneResult
import dev.nexadesk.client.protocol.GameStreamPairOutcome
import dev.nexadesk.client.protocol.HostControlOutcome
import dev.nexadesk.client.protocol.HostProbeOutcome
import dev.nexadesk.client.protocol.SunshineAppEntry
import dev.nexadesk.client.protocol.SunshineCrypto
import dev.nexadesk.client.protocol.SunshineHttpTransport
import dev.nexadesk.client.protocol.SunshineProtocolClient
import dev.nexadesk.client.security.ClientIdentityMaterial
import dev.nexadesk.client.security.ClientPreferences
import dev.nexadesk.client.security.PersistentKeystoreVault
import dev.nexadesk.client.security.TrustedHostRecord
import dev.nexadesk.client.streaming.GamingStreamLauncher
import dev.nexadesk.client.streaming.MoonlightEngineAvailability
import dev.nexadesk.client.streaming.StreamLaunchResult
import dev.nexadesk.client.wan.AndroidOverlayReadiness
import dev.nexadesk.client.wan.StreamingTransportMode
import dev.nexadesk.client.wan.WanProfilePreset
import dev.nexadesk.client.wan.WanRemoteManager
import dev.nexadesk.client.wan.WanRouteType
import dev.nexadesk.client.wan.WanSessionState
import dev.nexadesk.client.wan.WanTunnelState

data class GamingUiSnapshot(
    val sessionState: ClientSessionState = ClientSessionState.DISCONNECTED,
    val hosts: List<DiscoveredHost> = emptyList(),
    val selectedHostId: String? = null,
    val trustedHosts: List<TrustedHostRecord> = emptyList(),
    val apps: List<SunshineAppEntry> = emptyList(),
    val selectedAppId: String? = null,
    val activePinChallenge: String? = null,
    val diagnostic: String = "Ready for LAN discovery or manual host IP entry.",
    val scanningLan: Boolean = false,
    val pairingInProgress: Boolean = false,
    val lastMeasuredRttMs: Long? = null,
    val liveHostState: String = "",
    val liveCurrentGameId: Int = 0,
    val activeStreamPackage: String? = null,
    val permissions: SessionPermissions = SessionPermissions(),
    val quality: StreamQualityConfig = StreamQualityConfig(),
    val moonlightEngine: MoonlightEngineAvailability = MoonlightEngineAvailability(false, null, null, false),
    val controllers: List<AndroidControllerInfo> = emptyList(),
    val controllerDeadzone: Float = 0.08f,
    val allowPhoneVibrationFallback: Boolean = false,
    val clientUniqueIdHex: String = "",
    val controlPlaneState: ControlPlaneConnectionState = ControlPlaneConnectionState.DISCONNECTED,
    val controlPlaneServerAddr: String? = null,
    val controlPlaneSessionId: String? = null,
    val controlPlanePermissions: ControlPlaneDevicePermissions? = null,
    val controlPlaneHasToken: Boolean = false,
    val controlPlaneDiagnostic: String = "Control Plane not configured.",
    val wanSession: WanSessionState = WanSessionState()
)

/**
 * Coordinates real LAN discovery probes, GameStream 5-phase pairing, Android Keystore persistence,
 * mutual-TLS `/serverinfo` & `/applist` sync, and native Moonlight separate-process handoff.
 * Guarantees `GAMING_ACTIVE` is only entered when the live host confirms active streaming.
 */
class AndroidGamingCoordinator(
    private val vault: PersistentKeystoreVault,
    transport: SunshineHttpTransport,
    private val streamLauncher: GamingStreamLauncher,
    private val streamPollMaxAttempts: Int = 5,
    private val streamPollIntervalMs: Long = 500L,
    private val revertToReadyOnPollTimeout: Boolean = false,
    private val controlPlaneClient: ControlPlaneApiClient = ControlPlaneApiClient()
) {
    private val protocol = SunshineProtocolClient(transport)
    private val stateMachine = SessionStateMachine()
    private val identity: ClientIdentityMaterial = vault.getOrCreateClientIdentity()
    private val lock = Any()
    private var discoveryPreState: ClientSessionState? = null
    private var cpEndpointConfig: ControlPlaneEndpointConfig? = null
    private var cpSessionToken: String? = null
    private var cpActiveSessionId: String? = null

    private val initialPrefs = vault.getClientPreferences()
    private var state = GamingUiSnapshot(
        trustedHosts = vault.listTrustedHosts(),
        moonlightEngine = streamLauncher.probeEngine(),
        clientUniqueIdHex = identity.uniqueIdHex,
        quality = initialPrefs.quality,
        controllerDeadzone = initialPrefs.controllerDeadzone,
        allowPhoneVibrationFallback = initialPrefs.allowPhoneVibrationFallback,
        hosts = vault.listTrustedHosts().map { trusted ->
            DiscoveredHost(
                hostId = trusted.hostId,
                uniqueId = trusted.uniqueId,
                displayName = trusted.displayName,
                ipAddress = trusted.ipAddress,
                port = trusted.httpPort,
                httpsPort = trusted.httpsPort,
                source = DiscoverySource.SAVED_VAULT,
                hostFingerprintSha256 = trusted.serverCertSha256,
                onlineState = HostOnlineState.UNKNOWN,
                isPaired = true
            )
        },
        selectedHostId = vault.listTrustedHosts().firstOrNull()?.hostId
    )

    fun currentSnapshot(): GamingUiSnapshot = synchronized(lock) { state }

    fun refreshEngineProbe(): GamingUiSnapshot = synchronized(lock) {
        state = state.copy(moonlightEngine = streamLauncher.probeEngine())
        state
    }

    fun updateControllers(controllers: List<AndroidControllerInfo>): GamingUiSnapshot = synchronized(lock) {
        state = state.copy(controllers = controllers)
        state
    }

    fun setPhoneVibrationFallback(enabled: Boolean): GamingUiSnapshot = synchronized(lock) {
        state = state.copy(allowPhoneVibrationFallback = enabled)
        persistPreferencesLocked()
        state
    }

    fun setControllerDeadzone(deadzone: Float): GamingUiSnapshot = synchronized(lock) {
        val clamped = deadzone.takeIf { it.isFinite() }?.coerceIn(0f, 0.35f) ?: 0.08f
        state = state.copy(controllerDeadzone = clamped)
        persistPreferencesLocked()
        state
    }

    fun updateQuality(quality: StreamQualityConfig): GamingUiSnapshot = synchronized(lock) {
        val clamped = quality.copy(
            fps = quality.fps.coerceIn(30, 120),
            bitrateKbps = quality.bitrateKbps.coerceIn(4000, 50000)
        )
        state = state.copy(quality = clamped)
        persistPreferencesLocked()
        state
    }

    private fun persistPreferencesLocked() {
        vault.saveClientPreferences(
            ClientPreferences(
                quality = state.quality,
                controllerDeadzone = state.controllerDeadzone,
                allowPhoneVibrationFallback = state.allowPhoneVibrationFallback
            )
        )
    }

    fun selectHost(hostId: String): GamingUiSnapshot = synchronized(lock) {
        state = state.copy(selectedHostId = hostId)
        state
    }

    fun selectApp(appId: String): GamingUiSnapshot = synchronized(lock) {
        state = state.copy(selectedAppId = appId)
        state
    }

    fun setViewOnly(viewOnly: Boolean): GamingUiSnapshot = synchronized(lock) {
        state = state.copy(permissions = state.permissions.copy(input = !viewOnly))
        state
    }

    fun markDiscoveryStarted(): GamingUiSnapshot = synchronized(lock) {
        if (stateMachine.state != ClientSessionState.DISCOVERING) {
            discoveryPreState = stateMachine.state
        }
        val res = stateMachine.apply(SessionEvent.BeginDiscovery)
        state = state.copy(
            sessionState = stateMachine.state,
            scanningLan = res.isSuccess,
            diagnostic = if (res.isSuccess) {
                "Scanning LAN (_nvstream._tcp.) for Sunshine hosts..."
            } else {
                res.exceptionOrNull()?.message ?: state.diagnostic
            }
        )
        state
    }

    fun markDiscoveryFinished(diagnostic: String? = null): GamingUiSnapshot = synchronized(lock) {
        if (stateMachine.state == ClientSessionState.DISCOVERING) {
            val restoreReady = discoveryPreState == ClientSessionState.READY
            stateMachine.apply(SessionEvent.EndDiscovery(restoreReady = restoreReady))
        }
        discoveryPreState = null
        state = state.copy(
            sessionState = stateMachine.state,
            scanningLan = false,
            diagnostic = diagnostic ?: state.diagnostic
        )
        state
    }

    fun publishDiagnostic(diagnostic: String): GamingUiSnapshot = synchronized(lock) {
        state = state.copy(diagnostic = diagnostic)
        state
    }

    fun onNsdHostDiscovered(rawHost: DiscoveredHost): GamingUiSnapshot {
        synchronized(lock) {
            state = state.copy(hosts = HostAddressValidator.mergeHostList(state.hosts, rawHost))
        }
        return probeAndRefreshHost(rawHost.ipAddress, rawHost.port)
    }

    fun addManualHostAndProbe(rawIp: String, httpPort: Int = 47989): GamingUiSnapshot {
        val normalized = when (val validation = HostAddressValidator.validate(rawIp)) {
            is HostAddressValidation.Invalid -> {
                return synchronized(lock) {
                    state = state.copy(diagnostic = validation.reason)
                    state
                }
            }
            is HostAddressValidation.Valid -> validation.normalizedIp
        }
        val placeholder = DiscoveredHost(
            hostId = "manual-$normalized",
            displayName = "Host ($normalized)",
            ipAddress = normalized,
            port = httpPort,
            source = DiscoverySource.MANUAL_IP,
            hostFingerprintSha256 = "unverified-until-probe",
            onlineState = HostOnlineState.PROBING
        )
        synchronized(lock) {
            state = state.copy(
                hosts = HostAddressValidator.mergeHostList(state.hosts, placeholder),
                selectedHostId = placeholder.hostId,
                diagnostic = "Probing Sunshine /serverinfo at $normalized:$httpPort..."
            )
        }
        return probeAndRefreshHost(normalized, httpPort)
    }

    fun probeAndRefreshHost(ip: String, httpPort: Int = 47989): GamingUiSnapshot {
        val saved = vault.findByIp(ip)
        return when (val probe = protocol.probeHost(ip, httpPort, identity.uniqueIdHex)) {
            is HostProbeOutcome.Unreachable -> synchronized(lock) {
                val offline = DiscoveredHost(
                    hostId = saved?.hostId ?: "host-$ip",
                    uniqueId = saved?.uniqueId.orEmpty(),
                    displayName = saved?.displayName ?: "Host ($ip)",
                    ipAddress = ip,
                    port = httpPort,
                    httpsPort = saved?.httpsPort ?: 47984,
                    source = if (saved != null) DiscoverySource.SAVED_VAULT else DiscoverySource.MANUAL_IP,
                    hostFingerprintSha256 = saved?.serverCertSha256 ?: "unverified-until-pair",
                    onlineState = HostOnlineState.OFFLINE,
                    isPaired = saved != null,
                    diagnostic = probe.reason
                )
                state = state.copy(
                    hosts = HostAddressValidator.mergeHostList(state.hosts, offline),
                    diagnostic = "Host offline / unreachable at $ip:$httpPort — ${probe.reason}"
                )
                state
            }
            is HostProbeOutcome.Reachable -> {
                val info = probe.info
                val pairedInVault = vault.getTrustedHost(info.uniqueId)
                val updated = DiscoveredHost(
                    hostId = info.uniqueId,
                    uniqueId = info.uniqueId,
                    displayName = info.hostname,
                    ipAddress = ip,
                    port = httpPort,
                    httpsPort = info.httpsPort,
                    source = if (pairedInVault != null) DiscoverySource.SAVED_VAULT else DiscoverySource.MANUAL_IP,
                    hostFingerprintSha256 = pairedInVault?.serverCertSha256 ?: "unverified-until-pair",
                    onlineState = HostOnlineState.ONLINE,
                    lastLatencyMs = probe.rttMs,
                    isPaired = pairedInVault != null && info.paired,
                    serverState = info.state,
                    currentGameId = info.currentGameId
                )
                synchronized(lock) {
                    state = state.copy(
                        hosts = HostAddressValidator.mergeHostList(state.hosts, updated),
                        selectedHostId = updated.hostId,
                        lastMeasuredRttMs = probe.rttMs,
                        liveHostState = info.state,
                        liveCurrentGameId = info.currentGameId,
                        diagnostic = "Online: ${info.hostname} (${probe.rttMs} ms) — ${if (updated.isPaired) "Paired" else "Pair required"}"
                    )
                    state
                }
            }
        }
    }

    /**
     * Generates a 4-digit pairing PIN (unless an explicit test PIN is passed) and runs the real
     * 5-step GameStream pairing handshake, saving pinned credentials into `PersistentKeystoreVault`.
     */
    fun pairHost(
        host: DiscoveredHost,
        explicitPin4: String? = null,
        onProgress: (GamingUiSnapshot) -> Unit = {}
    ): GamingUiSnapshot {
        val pin = explicitPin4 ?: SunshineCrypto.generateRandomPin4()
        val existing = vault.getTrustedHost(host.uniqueId) ?: vault.findByIp(host.ipAddress)

        synchronized(lock) {
            stateMachine.apply(SessionEvent.BeginPairing)
            state = state.copy(
                sessionState = stateMachine.state,
                pairingInProgress = true,
                activePinChallenge = pin,
                diagnostic = "Enter PIN $pin in Sunshine Web UI (https://localhost:47990/pin) to authorize ${host.displayName}."
            )
            onProgress(state)
        }

        val outcome = protocol.pairWithHost(
            ip = host.ipAddress,
            httpPort = host.port,
            identity = identity,
            pin4 = pin,
            existingPinnedSha256 = existing?.serverCertSha256,
            onPhaseDiagnostic = { msg ->
                synchronized(lock) {
                    state = state.copy(diagnostic = msg)
                    onProgress(state)
                }
            }
        )

        return when (outcome) {
            is GameStreamPairOutcome.Paired -> {
                vault.saveTrustedHost(outcome.record)
                synchronized(lock) {
                    stateMachine.apply(SessionEvent.HostConnected)
                    stateMachine.apply(SessionEvent.BeginAuthentication)
                    stateMachine.apply(SessionEvent.AuthenticatedReady)
                    val refreshedHost = host.copy(
                        hostId = outcome.record.hostId,
                        uniqueId = outcome.record.uniqueId,
                        displayName = outcome.record.displayName,
                        httpsPort = outcome.record.httpsPort,
                        hostFingerprintSha256 = outcome.record.serverCertSha256,
                        onlineState = HostOnlineState.ONLINE,
                        isPaired = true
                    )
                    state = state.copy(
                        sessionState = stateMachine.state,
                        pairingInProgress = false,
                        activePinChallenge = null,
                        hosts = HostAddressValidator.mergeHostList(state.hosts, refreshedHost),
                        selectedHostId = refreshedHost.hostId,
                        trustedHosts = vault.listTrustedHosts(),
                        diagnostic = "Paired & certificate-pinned with ${outcome.record.displayName}."
                    )
                }
                connectAndSyncTrustedHost(outcome.record.hostId)
            }

            is GameStreamPairOutcome.HostIdentityMismatch -> failPairing(
                "SECURITY BLOCK: Host certificate fingerprint changed! Expected ${outcome.expectedSha256.take(16)}..., got ${outcome.actualSha256.take(16)}..."
            )
            is GameStreamPairOutcome.SignatureMitmDetected -> failPairing("SECURITY BLOCK: ${outcome.reason}")
            is GameStreamPairOutcome.PinRejected -> failPairing("Pairing rejected: ${outcome.reason}")
            GameStreamPairOutcome.PairingInProgressOnHost -> failPairing("Another pairing session is already in progress on the host.")
            is GameStreamPairOutcome.NetworkError -> failPairing("Pairing failed: ${outcome.reason}")
        }
    }

    private fun failPairing(reason: String): GamingUiSnapshot = synchronized(lock) {
        stateMachine.apply(SessionEvent.Fail(reason))
        state = state.copy(
            sessionState = stateMachine.state,
            pairingInProgress = false,
            activePinChallenge = null,
            diagnostic = reason
        )
        state
    }

    fun connectAndSyncTrustedHost(hostId: String): GamingUiSnapshot {
        val record = vault.getTrustedHost(hostId) ?: vault.findByIp(hostId)
            ?: return synchronized(lock) {
                state = state.copy(diagnostic = "No stored trusted credential for '$hostId'. Pair first.")
                state
            }

        return when (val sync = protocol.syncTrustedHost(record, identity)) {
            is HostControlOutcome.Failed -> synchronized(lock) {
                if (sync.isAuthOrCertFailure) {
                    stateMachine.apply(SessionEvent.Fail(sync.reason))
                } else {
                    stateMachine.apply(SessionEvent.ConnectionInterrupted(sync.reason))
                }
                state = state.copy(
                    sessionState = stateMachine.state,
                    diagnostic = sync.reason
                )
                state
            }
            is HostControlOutcome.Synced -> synchronized(lock) {
                if (stateMachine.state == ClientSessionState.RECONNECTING) {
                    val restoredMode = if (sync.serverInfo.isStreamingActive) EngineMode.GAMING else null
                    val res = stateMachine.apply(SessionEvent.ReconnectSucceeded(restoredMode))
                    if (res.isFailure) {
                        state = state.copy(
                            sessionState = stateMachine.state,
                            diagnostic = "Reconnect transition failed: ${res.exceptionOrNull()?.message}"
                        )
                        return@synchronized state
                    }
                } else if (stateMachine.state != ClientSessionState.READY &&
                    stateMachine.state != ClientSessionState.GAMING_ACTIVE &&
                    stateMachine.state != ClientSessionState.STARTING_GAMING
                ) {
                    val c = stateMachine.apply(SessionEvent.HostConnected)
                    val a = if (c.isSuccess) stateMachine.apply(SessionEvent.BeginAuthentication) else c
                    val r = if (a.isSuccess) stateMachine.apply(SessionEvent.AuthenticatedReady) else a
                    if (r.isFailure) {
                        state = state.copy(
                            sessionState = stateMachine.state,
                            diagnostic = "Host reachable, but session cannot transition from ${stateMachine.state}: ${r.exceptionOrNull()?.message}"
                        )
                        return@synchronized state
                    }
                }

                if (sync.serverInfo.isStreamingActive && stateMachine.state == ClientSessionState.STARTING_GAMING) {
                    stateMachine.apply(SessionEvent.ModeStreamStarted(EngineMode.GAMING))
                } else if (!sync.serverInfo.isStreamingActive && stateMachine.state == ClientSessionState.GAMING_ACTIVE) {
                    stateMachine.apply(SessionEvent.RequestStopMode)
                    stateMachine.apply(SessionEvent.ModeStopped)
                }

                vault.saveTrustedHost(record.copy(lastSeenEpochSecs = System.currentTimeMillis() / 1000L))
                val updatedHost = DiscoveredHost(
                    hostId = record.hostId,
                    uniqueId = record.uniqueId,
                    displayName = sync.serverInfo.hostname,
                    ipAddress = record.ipAddress,
                    port = record.httpPort,
                    httpsPort = record.httpsPort,
                    source = DiscoverySource.SAVED_VAULT,
                    hostFingerprintSha256 = record.serverCertSha256,
                    onlineState = HostOnlineState.ONLINE,
                    lastLatencyMs = sync.rttMs,
                    isPaired = true,
                    serverState = sync.serverInfo.state,
                    currentGameId = sync.serverInfo.currentGameId
                )
                val nextSelectedApp = if (sync.apps.any { it.id == state.selectedAppId }) {
                    state.selectedAppId
                } else {
                    sync.apps.firstOrNull()?.id
                }
                val baseDiag = "Authenticated TLS session ready (${sync.rttMs} ms, ${sync.apps.size} host apps)."
                val fullDiag = if (sync.appsWarning != null) "$baseDiag ${sync.appsWarning}" else baseDiag
                state = state.copy(
                    sessionState = stateMachine.state,
                    hosts = HostAddressValidator.mergeHostList(state.hosts, updatedHost),
                    selectedHostId = record.hostId,
                    trustedHosts = vault.listTrustedHosts(),
                    apps = sync.apps,
                    selectedAppId = nextSelectedApp,
                    lastMeasuredRttMs = sync.rttMs,
                    liveHostState = sync.serverInfo.state,
                    liveCurrentGameId = sync.serverInfo.currentGameId,
                    diagnostic = fullDiag
                )
                state
            }
        }
    }

    fun requestMode(mode: EngineMode): GamingUiSnapshot {
        if (mode == EngineMode.DESKTOP) {
            return synchronized(lock) {
                state = state.copy(
                    diagnostic = "Desktop Mode live launch stays gated (CONDITIONAL_NOT_IMPLEMENTED) pending host HDR/WebRTC audio completion."
                )
                state
            }
        }

        val current = synchronized(lock) { state }
        val hostId = current.selectedHostId
            ?: return synchronized(lock) {
                state = state.copy(diagnostic = "Select and pair a host before starting Gaming Mode.")
                state
            }
        val trusted = vault.getTrustedHost(hostId)
            ?: return synchronized(lock) {
                state = state.copy(diagnostic = "Selected host is not paired yet.")
                state
            }
        val app = current.apps.firstOrNull { it.id == current.selectedAppId } ?: current.apps.firstOrNull()
            ?: SunshineAppEntry(id = "0", title = "Desktop / Sunshine Default", isHdrSupported = false)

        if (current.sessionState != ClientSessionState.READY) {
            return synchronized(lock) {
                state = state.copy(diagnostic = "Host session must be READY before launching Gaming (current: ${current.sessionState}).")
                state
            }
        }

        synchronized(lock) {
            stateMachine.apply(SessionEvent.RequestStartMode(EngineMode.GAMING))
            state = state.copy(
                sessionState = stateMachine.state,
                diagnostic = "Dispatching native Moonlight handoff for '${app.title}'; awaiting host stream confirmation..."
            )
        }

        return when (val launch = streamLauncher.launchGameStream(trusted, app)) {
            is StreamLaunchResult.EngineMissing -> synchronized(lock) {
                stateMachine.apply(SessionEvent.ExplicitCancel)
                state = state.copy(
                    sessionState = stateMachine.state,
                    activeStreamPackage = null,
                    diagnostic = launch.reason
                )
                state
            }
            is StreamLaunchResult.LaunchError -> synchronized(lock) {
                stateMachine.apply(SessionEvent.Fail(launch.reason))
                state = state.copy(
                    sessionState = stateMachine.state,
                    activeStreamPackage = null,
                    diagnostic = launch.reason
                )
                state
            }
            is StreamLaunchResult.HandoffDispatched -> {
                synchronized(lock) {
                    state = state.copy(
                        activeStreamPackage = launch.targetPackage,
                        diagnostic = "Native Moonlight (${launch.targetPackage}) launched; polling host /serverinfo for live active stream..."
                    )
                }
                pollHostStreamActivation(
                    hostId = trusted.hostId,
                    maxAttempts = streamPollMaxAttempts,
                    intervalMs = streamPollIntervalMs,
                    revertOnTimeout = revertToReadyOnPollTimeout
                )
            }
        }
    }

    /**
     * Queries live host `/serverinfo` over TLS using bounded retries.
     * Never sets `GAMING_ACTIVE` unless the live host confirms an active stream.
     */
    fun pollHostStreamActivation(
        hostId: String,
        maxAttempts: Int = 1,
        intervalMs: Long = 0L,
        revertOnTimeout: Boolean = false
    ): GamingUiSnapshot {
        val attempts = maxAttempts.coerceAtLeast(1)
        var latest = currentSnapshot()
        for (attempt in 1..attempts) {
            latest = connectAndSyncTrustedHost(hostId)
            if (latest.sessionState == ClientSessionState.GAMING_ACTIVE) {
                return latest
            }
            if (latest.sessionState != ClientSessionState.STARTING_GAMING) {
                // Propagate RECONNECTING / ERROR / READY diagnostics honestly without overwriting.
                return latest
            }
            if (attempt < attempts && intervalMs > 0L) {
                try {
                    Thread.sleep(intervalMs)
                } catch (_: InterruptedException) {
                    Thread.currentThread().interrupt()
                    break
                }
            }
        }

        return synchronized(lock) {
            if (stateMachine.state == ClientSessionState.STARTING_GAMING &&
                !state.liveHostState.endsWith("_BUSY", ignoreCase = true) &&
                state.liveCurrentGameId == 0
            ) {
                val hostStateLabel = state.liveHostState.ifBlank { "FREE" }
                if (revertOnTimeout) {
                    stateMachine.apply(SessionEvent.ExplicitCancel)
                    state = state.copy(
                        sessionState = stateMachine.state,
                        activeStreamPackage = null,
                        diagnostic = "Stream confirmation timeout after $attempts checks (host=$hostStateLabel); returned to READY."
                    )
                } else {
                    state = state.copy(
                        diagnostic = "Moonlight opened; waiting for host RTSP confirmation ($attempts checks, host state=$hostStateLabel). Tap Sync Host Status or Stop Stream."
                    )
                }
            }
            state
        }
    }

    /**
     * Stops only Desktop Mode UI state without ever sending a Sunshine Gaming `/cancel` request.
     */
    fun stopDesktopMode(): GamingUiSnapshot = synchronized(lock) {
        if (stateMachine.state == ClientSessionState.STARTING_DESKTOP ||
            stateMachine.state == ClientSessionState.DESKTOP_ACTIVE
        ) {
            stateMachine.apply(SessionEvent.RequestStopMode)
            stateMachine.apply(SessionEvent.ModeStopped)
        }
        state = state.copy(
            sessionState = stateMachine.state,
            diagnostic = "Desktop Mode stays gated (CONDITIONAL_NOT_IMPLEMENTED); Gaming session unaffected."
        )
        state
    }

    fun stopGamingStream(): GamingUiSnapshot {
        val host = synchronized(lock) { state.selectedHostId }?.let { vault.getTrustedHost(it) }
        synchronized(lock) {
            stateMachine.apply(SessionEvent.RequestStopMode)
            state = state.copy(
                sessionState = stateMachine.state,
                diagnostic = "Sending /cancel to host and clearing active inputs..."
            )
        }
        val cancelResult = if (host != null) protocol.cancelActiveStream(host, identity) else Result.success(Unit)
        return synchronized(lock) {
            stateMachine.apply(SessionEvent.ModeStopped)
            state = state.copy(
                sessionState = stateMachine.state,
                activeStreamPackage = null,
                liveCurrentGameId = 0,
                liveHostState = "SUNSHINE_SERVER_FREE",
                diagnostic = if (cancelResult.isSuccess) {
                    "Streaming stopped cleanly on host."
                } else {
                    "Local session stopped; host /cancel warning: ${cancelResult.exceptionOrNull()?.message}"
                }
            )
            state
        }
    }

    fun unpairAndRevoke(hostId: String): GamingUiSnapshot {
        val existing = vault.getTrustedHost(hostId)
        if (existing != null) {
            protocol.unpairFromHost(existing, identity)
        }
        vault.revokeAndRemoveHost(hostId)
        return synchronized(lock) {
            stateMachine.apply(SessionEvent.Disconnect)
            state = state.copy(
                sessionState = stateMachine.state,
                trustedHosts = vault.listTrustedHosts(),
                apps = emptyList(),
                selectedAppId = null,
                activeStreamPackage = null,
                hosts = state.hosts.map {
                    if (it.hostId == hostId || it.uniqueId == hostId) {
                        it.copy(isPaired = false, hostFingerprintSha256 = "unverified-until-pair", source = DiscoverySource.MANUAL_IP)
                    } else it
                },
                diagnostic = "Revoked host pairing & deleted encrypted local credential."
            )
            state
        }
    }

    fun disconnectSession(reason: String = "Disconnected cleanly and released inputs."): GamingUiSnapshot = synchronized(lock) {
        stateMachine.apply(SessionEvent.Disconnect)
        state = state.copy(
            sessionState = stateMachine.state,
            activePinChallenge = null,
            pairingInProgress = false,
            activeStreamPackage = null,
            diagnostic = reason
        )
        state
    }

    fun onAppBackgrounded(): GamingUiSnapshot = synchronized(lock) {
        if (stateMachine.state == ClientSessionState.GAMING_ACTIVE) {
            stateMachine.apply(SessionEvent.ConnectionInterrupted("Android client moved to background"))
        }
        state = state.copy(
            sessionState = stateMachine.state,
            diagnostic = if (stateMachine.state == ClientSessionState.RECONNECTING) {
                "Backgrounded during stream; inputs zeroed. Resyncing with host on resume."
            } else {
                state.diagnostic
            }
        )
        state
    }

    /**
     * Reconnects and resyncs with a trusted host using bounded exponential backoff on transient failures.
     */
    fun reconnectWithBackoff(
        hostId: String,
        maxAttempts: Int = 3,
        baseDelayMs: Long = 100L
    ): GamingUiSnapshot {
        val attempts = maxAttempts.coerceIn(1, 5)
        var latest = currentSnapshot()
        var triesDone = 0
        for (attempt in 1..attempts) {
            triesDone = attempt
            latest = connectAndSyncTrustedHost(hostId)
            if (latest.sessionState == ClientSessionState.READY ||
                latest.sessionState == ClientSessionState.GAMING_ACTIVE
            ) {
                return latest
            }
            if (latest.sessionState == ClientSessionState.ERROR) {
                // Auth or certificate pin mismatch is fatal; do not retry blindly.
                return latest
            }
            if (attempt < attempts && baseDelayMs > 0L) {
                val delayMs = baseDelayMs * (1L shl (attempt - 1))
                try {
                    Thread.sleep(delayMs)
                } catch (_: InterruptedException) {
                    Thread.currentThread().interrupt()
                    break
                }
            }
        }
        return synchronized(lock) {
            state = state.copy(
                diagnostic = "Reconnect paused after $triesDone attempt(s): ${state.diagnostic}"
            )
            state
        }
    }

    fun onAppResumed(): GamingUiSnapshot {
        val current = refreshEngineProbe()
        val hostId = current.selectedHostId ?: return current
        if (current.sessionState == ClientSessionState.RECONNECTING || current.sessionState == ClientSessionState.STARTING_GAMING) {
            return reconnectWithBackoff(hostId, maxAttempts = 2, baseDelayMs = 80L)
        }
        return current
    }

    fun probeControlPlaneHealth(
        hostIp: String,
        port: Int,
        expectedCertSha256Hex: String,
        allowLoopbackForTests: Boolean = false
    ): GamingUiSnapshot {
        val cfg = ControlPlaneEndpointConfig(
            hostIp = hostIp.trim(),
            port = port,
            expectedCertSha256Hex = expectedCertSha256Hex.trim().lowercase(),
            allowLoopbackForTests = allowLoopbackForTests
        )
        return when (val res = controlPlaneClient.healthz(cfg)) {
            is ControlPlaneResult.Success -> synchronized(lock) {
                cpEndpointConfig = cfg
                state = state.copy(
                    controlPlaneState = controlPlaneClient.connectionState,
                    controlPlaneServerAddr = "${cfg.hostIp}:${cfg.port}",
                    controlPlaneDiagnostic = "Control Plane pinned TLS healthy (host=${res.value.hostId}, proto=${res.value.protocolVersion}, proxy=${res.value.streamingProxyEnabled})."
                )
                state
            }
            is ControlPlaneResult.Failure -> synchronized(lock) {
                state = state.copy(
                    controlPlaneState = controlPlaneClient.connectionState,
                    controlPlaneServerAddr = "${cfg.hostIp}:${cfg.port}",
                    controlPlaneDiagnostic = "Control Plane probe failed [${res.code}]: ${res.message}"
                )
                state
            }
        }
    }

    fun pairWithControlPlaneQr(
        pairingUri: String,
        pairingPin: String,
        port: Int = ControlPlaneEndpointConfig.DEFAULT_CONTROL_PLANE_PORT,
        deviceName: String = "Moto G34 Android Client",
        allowLoopbackForTests: Boolean = false
    ): GamingUiSnapshot {
        val qr = ControlPlaneApiClient.parseQrPairingUri(pairingUri)
            ?: return synchronized(lock) {
                state = state.copy(
                    controlPlaneState = ControlPlaneConnectionState.FAILED,
                    controlPlaneDiagnostic = "Invalid or secret-bearing Control Plane QR pairing URI."
                )
                state
            }
        val cfg = ControlPlaneEndpointConfig(
            hostIp = qr.lanIp,
            port = port,
            expectedCertSha256Hex = qr.hostFingerprintSha256,
            allowLoopbackForTests = allowLoopbackForTests
        )
        val deviceId = "android-${identity.uniqueIdHex}"
        return when (val res = controlPlaneClient.confirmPairing(
            config = cfg,
            qr = qr,
            pairingPin = pairingPin,
            deviceId = deviceId,
            deviceName = deviceName,
            engineMode = "gaming",
            deviceType = "android"
        )) {
            is ControlPlaneResult.Success -> synchronized(lock) {
                cpEndpointConfig = cfg
                cpSessionToken = res.value.sessionToken
                cpActiveSessionId = res.value.session.sessionId
                state = state.copy(
                    controlPlaneState = controlPlaneClient.connectionState,
                    controlPlaneServerAddr = "${cfg.hostIp}:${cfg.port}",
                    controlPlaneSessionId = res.value.session.sessionId,
                    controlPlanePermissions = res.value.device.permissions,
                    controlPlaneHasToken = true,
                    controlPlaneDiagnostic = "Paired Control Plane session '${res.value.session.sessionId}' (files=${res.value.device.permissions.files}, clipboard=${res.value.device.permissions.clipboard}, proxied=${res.value.streamingEngineProxied})."
                )
                state
            }
            is ControlPlaneResult.Failure -> synchronized(lock) {
                state = state.copy(
                    controlPlaneState = controlPlaneClient.connectionState,
                    controlPlaneServerAddr = "${cfg.hostIp}:${cfg.port}",
                    controlPlaneDiagnostic = "Control Plane pairing failed [${res.code}]: ${res.message}"
                )
                state
            }
        }
    }

    fun refreshControlPlaneSession(): GamingUiSnapshot {
        val (cfg, tok) = synchronized(lock) { cpEndpointConfig to cpSessionToken }
        if (cfg == null || tok.isNullOrBlank()) {
            return synchronized(lock) {
                state = state.copy(controlPlaneDiagnostic = "Pair with Control Plane first before verifying session.")
                state
            }
        }
        return when (val res = controlPlaneClient.getCurrentSession(cfg, tok)) {
            is ControlPlaneResult.Success -> synchronized(lock) {
                if (res.value.device.revoked) {
                    cpSessionToken = null
                    cpActiveSessionId = null
                    state = state.copy(
                        controlPlaneState = ControlPlaneConnectionState.DISCONNECTED,
                        controlPlaneSessionId = null,
                        controlPlaneHasToken = false,
                        controlPlaneDiagnostic = "Device revoked on Control Plane host; session cleared."
                    )
                } else {
                    state = state.copy(
                        controlPlaneState = controlPlaneClient.connectionState,
                        controlPlaneSessionId = res.value.session.sessionId,
                        controlPlanePermissions = res.value.device.permissions,
                        controlPlaneHasToken = true,
                        controlPlaneDiagnostic = "Control Plane session '${res.value.session.sessionId}' state=${res.value.session.state}."
                    )
                }
                state
            }
            is ControlPlaneResult.Failure -> synchronized(lock) {
                if (res.isAuthError) {
                    cpSessionToken = null
                    cpActiveSessionId = null
                }
                state = state.copy(
                    controlPlaneState = controlPlaneClient.connectionState,
                    controlPlaneSessionId = cpActiveSessionId,
                    controlPlaneHasToken = cpSessionToken != null,
                    controlPlaneDiagnostic = "Control Plane session rejected [${res.code}]: ${res.message}"
                )
                state
            }
        }
    }

    fun disconnectControlPlaneSession(): GamingUiSnapshot {
        val (cfg, sid, tok) = synchronized(lock) { Triple(cpEndpointConfig, cpActiveSessionId, cpSessionToken) }
        if (cfg == null || sid.isNullOrBlank() || tok.isNullOrBlank()) {
            return synchronized(lock) {
                cpSessionToken = null
                cpActiveSessionId = null
                state = state.copy(
                    controlPlaneState = ControlPlaneConnectionState.DISCONNECTED,
                    controlPlaneSessionId = null,
                    controlPlaneHasToken = false,
                    controlPlaneDiagnostic = "Control Plane session disconnected."
                )
                state
            }
        }
        val res = controlPlaneClient.disconnectSession(cfg, sid, tok)
        return synchronized(lock) {
            cpSessionToken = null
            cpActiveSessionId = null
            state = state.copy(
                controlPlaneState = ControlPlaneConnectionState.DISCONNECTED,
                controlPlaneSessionId = null,
                controlPlaneHasToken = false,
                controlPlaneDiagnostic = when (res) {
                    is ControlPlaneResult.Success -> "Control Plane session '$sid' disconnected cleanly."
                    is ControlPlaneResult.Failure -> "Local token cleared; host disconnect returned [${res.code}]: ${res.message}"
                }
            )
            state
        }
    }

    // ── Phase 8 Secure WAN / Internet Remote Desktop ───────────────────────────

    fun selectTransportMode(mode: StreamingTransportMode): GamingUiSnapshot = synchronized(lock) {
        val currentWan = state.wanSession
        val nextTunnel = when {
            mode.worksOfflineWithoutInternet() -> WanTunnelState.DISABLED
            currentWan.tunnelState == WanTunnelState.CONNECTED_DIRECT ||
                currentWan.tunnelState == WanTunnelState.CONNECTED_RELAYED -> currentWan.tunnelState
            else -> WanTunnelState.DISABLED
        }
        val nextMsg = when {
            mode == StreamingTransportMode.USB_WIRED ->
                "Local USB Streaming active (offline capable; no Internet required)."
            mode == StreamingTransportMode.LOCAL_WIFI ->
                "Local Wi-Fi Streaming active (offline LAN capable; no Internet required)."
            else -> nextTunnel.statusMessage()
        }
        state = state.copy(
            wanSession = currentWan.copy(
                transportMode = mode,
                tunnelState = nextTunnel,
                statusMessage = nextMsg
            ),
            diagnostic = "Transport mode switched to ${mode.label}."
        )
        state
    }

    fun selectWanProfile(
        preset: WanProfilePreset,
        customBitrateKbps: Int? = null
    ): GamingUiSnapshot = synchronized(lock) {
        val currentWan = state.wanSession
        val requestedBitrate = (customBitrateKbps ?: preset.bitrateKbps).coerceIn(1_500, 30_000)
        val effectiveBitrate = if (currentWan.overlayReadiness.isMeteredMobileData) {
            requestedBitrate.coerceAtMost(currentWan.maxMobileBitrateKbps)
        } else {
            requestedBitrate
        }
        val updatedWan = currentWan.copy(
            profilePreset = preset,
            currentBitrateKbps = effectiveBitrate,
            dataCapWarning = if (currentWan.overlayReadiness.isMeteredMobileData && requestedBitrate > currentWan.maxMobileBitrateKbps) {
                "Bitrate capped at ${currentWan.maxMobileBitrateKbps / 1000} Mbps on metered mobile data."
            } else {
                currentWan.dataCapWarning
            }
        )
        state = state.copy(
            quality = preset.toStreamQualityConfig(state.quality.audioFxOn).copy(bitrateKbps = effectiveBitrate),
            wanSession = updatedWan,
            diagnostic = "WAN stream profile set to ${preset.label} (${preset.resolution}@${preset.fps}fps, ${effectiveBitrate / 1000.0} Mbps, ~${WanRemoteManager.estimatedGbPerHour(effectiveBitrate)} GB/hr)."
        )
        state
    }

    fun updateOverlayReadiness(readiness: AndroidOverlayReadiness): GamingUiSnapshot = synchronized(lock) {
        val currentWan = state.wanSession
        val effectiveBitrate = if (readiness.isMeteredMobileData) {
            currentWan.currentBitrateKbps.coerceAtMost(currentWan.maxMobileBitrateKbps)
        } else {
            currentWan.currentBitrateKbps
        }
        state = state.copy(
            wanSession = currentWan.copy(
                overlayReadiness = readiness,
                currentBitrateKbps = effectiveBitrate
            )
        )
        state
    }

    fun refreshWanControlPlaneStatus(): GamingUiSnapshot {
        val (cfg, tok) = synchronized(lock) { cpEndpointConfig to cpSessionToken }
        if (cfg == null || tok.isNullOrBlank()) {
            return synchronized(lock) {
                val nextWan = state.wanSession.copy(
                    remoteAccessAuthorized = false,
                    tunnelState = WanTunnelState.WAITING_FOR_AUTHORIZATION,
                    statusMessage = "Waiting for device authorization."
                )
                state = state.copy(
                    wanSession = nextWan,
                    controlPlaneDiagnostic = "Pair with Control Plane first to inspect WAN host status."
                )
                state
            }
        }
        return when (val res = controlPlaneClient.getWanStatus(cfg, tok)) {
            is ControlPlaneResult.Success -> synchronized(lock) {
                val payload = res.value
                @Suppress("UNCHECKED_CAST")
                val policy = payload["policy"] as? Map<String, Any?>
                val enabled = (policy?.get("remote_access_enabled") as? Boolean)
                    ?: (payload["remote_access_enabled"] as? Boolean)
                    ?: false
                val overlayIp = (payload["overlay_ip"] as? String).orEmpty()
                val rawRoute = (payload["route_type"] as? String).orEmpty()
                val route = parseWanRouteType(rawRoute)
                val tunnel = when {
                    !enabled -> WanTunnelState.DISABLED
                    route == WanRouteType.UNREACHABLE -> WanTunnelState.PREPARING
                    route == WanRouteType.DIRECT_PEER_TO_PEER -> WanTunnelState.CONNECTED_DIRECT
                    else -> WanTunnelState.CONNECTED_RELAYED
                }
                state = state.copy(
                    wanSession = state.wanSession.copy(
                        remoteAccessAuthorized = enabled,
                        hostOnline = enabled || payload["ok"] == true,
                        hostOverlayIp = overlayIp.ifBlank { state.wanSession.hostOverlayIp },
                        routeType = route,
                        tunnelState = tunnel,
                        statusMessage = tunnel.statusMessage()
                    ),
                    controlPlaneDiagnostic = if (enabled) {
                        "WAN policy enabled on host (${route.wireName})."
                    } else {
                        "WAN remote access is disabled by default on Windows Host."
                    }
                )
                state
            }
            is ControlPlaneResult.Failure -> synchronized(lock) {
                state = state.copy(
                    wanSession = state.wanSession.copy(
                        remoteAccessAuthorized = false,
                        tunnelState = WanTunnelState.ERROR,
                        routeType = WanRouteType.UNREACHABLE,
                        statusMessage = "Control Plane WAN probe failed [${res.code}]: ${res.message}"
                    ),
                    controlPlaneDiagnostic = "WAN status probe failed [${res.code}]: ${res.message}"
                )
                state
            }
        }
    }

    fun authorizeAndLaunchWanDesktop(
        overlayIpInput: String,
        expectedPeerPublicKey: String? = null
    ): GamingUiSnapshot {
        val currentSnapshot = synchronized(lock) { state }
        if (currentSnapshot.wanSession.transportMode != StreamingTransportMode.SECURE_WAN_INTERNET) {
            return synchronized(lock) {
                state = state.copy(
                    wanSession = state.wanSession.copy(
                        tunnelState = WanTunnelState.ERROR,
                        statusMessage = "Switch to Remote Internet Streaming mode first."
                    ),
                    diagnostic = "Switch mode to Remote Internet Streaming before launching WAN desktop."
                )
                state
            }
        }

        val trimmedKey = expectedPeerPublicKey?.trim().orEmpty()
        if (trimmedKey.isNotEmpty() && !WanRemoteManager.isValidPeerPublicKey(trimmedKey)) {
            return synchronized(lock) {
                state = state.copy(
                    wanSession = state.wanSession.copy(
                        tunnelState = WanTunnelState.ERROR,
                        routeType = WanRouteType.UNREACHABLE,
                        peerIdentityVerified = false,
                        statusMessage = "Invalid overlay Peer PublicKey format."
                    ),
                    diagnostic = "Invalid overlay Peer PublicKey format; verify Tailscale/WireGuard nodekey."
                )
                state
            }
        }

        val overlayIp = when (val v = WanRemoteManager.validateOverlayIp(overlayIpInput)) {
            is HostAddressValidation.Invalid -> {
                return synchronized(lock) {
                    state = state.copy(
                        wanSession = state.wanSession.copy(
                            tunnelState = WanTunnelState.ERROR,
                            routeType = WanRouteType.UNREACHABLE,
                            statusMessage = v.reason
                        ),
                        diagnostic = v.reason
                    )
                    state
                }
            }
            is HostAddressValidation.Valid -> v.normalizedIp
        }

        val (cfg, tok) = synchronized(lock) { cpEndpointConfig to cpSessionToken }
        if (cfg == null || tok.isNullOrBlank()) {
            return synchronized(lock) {
                state = state.copy(
                    wanSession = state.wanSession.copy(
                        hostOverlayIp = overlayIp,
                        remoteAccessAuthorized = false,
                        tunnelState = WanTunnelState.WAITING_FOR_AUTHORIZATION,
                        routeType = WanRouteType.UNREACHABLE,
                        statusMessage = WanTunnelState.WAITING_FOR_AUTHORIZATION.statusMessage()
                    ),
                    diagnostic = "Pair and authenticate this device with Control Plane before opening a WAN session."
                )
                state
            }
        }

        synchronized(lock) {
            state = state.copy(
                wanSession = state.wanSession.copy(
                    hostOverlayIp = overlayIp,
                    tunnelState = WanTunnelState.CONNECTING,
                    statusMessage = WanTunnelState.CONNECTING.statusMessage()
                )
            )
        }

        val authRes = controlPlaneClient.authorizeWanSession(
            config = cfg,
            sessionToken = tok,
            overlayIp = overlayIp,
            profilePreset = currentSnapshot.wanSession.profilePreset.wireName,
            peerPublicKey = trimmedKey.ifEmpty { null }
        )
        if (authRes is ControlPlaneResult.Failure) {
            val isRevokedOrDisabled = authRes.httpStatus == 401 || authRes.httpStatus == 403
            return synchronized(lock) {
                val nextTunnel = if (isRevokedOrDisabled) WanTunnelState.DISABLED else WanTunnelState.ERROR
                state = state.copy(
                    wanSession = state.wanSession.copy(
                        remoteAccessAuthorized = false,
                        tunnelState = nextTunnel,
                        routeType = WanRouteType.UNREACHABLE,
                        statusMessage = "WAN authorization denied [${authRes.code}]: ${authRes.message}"
                    ),
                    diagnostic = "WAN authorization rejected [${authRes.code}]: ${authRes.message}"
                )
                state
            }
        }

        val authMap = (authRes as ControlPlaneResult.Success).value
        val authRoute = parseWanRouteType((authMap["route_type"] as? String).orEmpty())
            .let { if (it == WanRouteType.UNREACHABLE) WanRouteType.PEER_RELAY else it }

        // Never claim WAN connected until overlay Sunshine /serverinfo is genuinely reachable!
        return when (val probe = protocol.probeHost(overlayIp, 47989, identity.uniqueIdHex)) {
            is HostProbeOutcome.Unreachable -> synchronized(lock) {
                state = state.copy(
                    wanSession = state.wanSession.copy(
                        hostOverlayIp = overlayIp,
                        hostOnline = false,
                        remoteAccessAuthorized = true,
                        tunnelState = WanTunnelState.ERROR,
                        routeType = WanRouteType.UNREACHABLE,
                        statusMessage = "Overlay host $overlayIp unreachable on Sunshine port 47989 (${probe.reason})."
                    ),
                    diagnostic = "WAN authorized by Control Plane, but Sunshine at $overlayIp:47989 is unreachable: ${probe.reason}"
                )
                state
            }
            is HostProbeOutcome.Reachable -> {
                val info = probe.info
                val trusted = vault.getTrustedHost(info.uniqueId) ?: vault.findByIp(overlayIp)
                if (trusted == null || !info.paired) {
                    return synchronized(lock) {
                        state = state.copy(
                            wanSession = state.wanSession.copy(
                                hostOverlayIp = overlayIp,
                                hostOnline = true,
                                remoteAccessAuthorized = true,
                                tunnelState = WanTunnelState.WAITING_FOR_AUTHORIZATION,
                                routeType = authRoute,
                                lastRttMs = probe.rttMs.toDouble(),
                                statusMessage = "Host ${info.hostname} reachable on overlay IP $overlayIp (${probe.rttMs} ms) — pair host certificate before streaming."
                            ),
                            diagnostic = "Overlay host ${info.hostname} reachable at $overlayIp, but Sunshine client pairing is required."
                        )
                        state
                    }
                }

                val desktopEntry = WanRemoteManager.resolveDesktopAppEntry(state.apps)
                    ?: SunshineAppEntry(id = "0", title = "Desktop", isHdrSupported = false)
                val targetTrusted = trusted.copy(ipAddress = overlayIp)
                when (val launch = streamLauncher.launchGameStream(targetTrusted, desktopEntry)) {
                    is StreamLaunchResult.HandoffDispatched -> synchronized(lock) {
                        val connectedTunnel = if (authRoute == WanRouteType.DIRECT_PEER_TO_PEER) {
                            WanTunnelState.CONNECTED_DIRECT
                        } else {
                            WanTunnelState.CONNECTED_RELAYED
                        }
                        state = state.copy(
                            activeStreamPackage = launch.targetPackage,
                            lastMeasuredRttMs = probe.rttMs,
                            wanSession = state.wanSession.copy(
                                hostOverlayIp = overlayIp,
                                peerPublicKey = trimmedKey,
                                peerIdentityVerified = trimmedKey.isNotEmpty() || info.paired,
                                hostOnline = true,
                                remoteAccessAuthorized = true,
                                tunnelState = connectedTunnel,
                                routeType = authRoute,
                                lastRttMs = probe.rttMs.toDouble(),
                                statusMessage = connectedTunnel.statusMessage()
                            ),
                            diagnostic = "WAN Desktop stream launched via ${authRoute.wireName} to $overlayIp (${probe.rttMs} ms)."
                        )
                        state
                    }
                    is StreamLaunchResult.EngineMissing -> synchronized(lock) {
                        state = state.copy(
                            wanSession = state.wanSession.copy(
                                hostOverlayIp = overlayIp,
                                hostOnline = true,
                                remoteAccessAuthorized = true,
                                tunnelState = WanTunnelState.PREPARING,
                                routeType = authRoute,
                                lastRttMs = probe.rttMs.toDouble(),
                                statusMessage = launch.reason
                            ),
                            diagnostic = launch.reason
                        )
                        state
                    }
                    is StreamLaunchResult.LaunchError -> synchronized(lock) {
                        state = state.copy(
                            wanSession = state.wanSession.copy(
                                hostOverlayIp = overlayIp,
                                hostOnline = true,
                                remoteAccessAuthorized = true,
                                tunnelState = WanTunnelState.ERROR,
                                routeType = WanRouteType.UNREACHABLE,
                                lastRttMs = probe.rttMs.toDouble(),
                                statusMessage = launch.reason
                            ),
                            diagnostic = launch.reason
                        )
                        state
                    }
                }
            }
        }
    }

    fun applyWanNetworkMetrics(
        rttMs: Double?,
        jitterMs: Double?,
        lossPct: Double?,
        downloadMbps: Double?,
        elapsedSecs: Long
    ): GamingUiSnapshot = synchronized(lock) {
        val currentWan = state.wanSession
        val sessionGb = WanRemoteManager.estimatedSessionGb(currentWan.currentBitrateKbps, elapsedSecs)
        val decision = WanRemoteManager.evaluateAdaptation(
            currentPreset = currentWan.profilePreset,
            currentBitrateKbps = currentWan.currentBitrateKbps,
            maxMobileBitrateKbps = currentWan.maxMobileBitrateKbps,
            onMobileData = currentWan.overlayReadiness.isMeteredMobileData,
            mobileDataCapGb = currentWan.mobileDataCapGb,
            consumedGb = sessionGb,
            jitterMs = jitterMs,
            packetLossPct = lossPct,
            availableDownloadMbps = downloadMbps
        )
        val severeDegradation = (lossPct != null && lossPct >= 5.0) || (jitterMs != null && jitterMs >= 50.0)
        val nextTunnel = if (severeDegradation &&
            (currentWan.tunnelState == WanTunnelState.CONNECTED_DIRECT ||
                currentWan.tunnelState == WanTunnelState.CONNECTED_RELAYED)
        ) {
            WanTunnelState.INSUFFICIENT_QUALITY
        } else {
            currentWan.tunnelState
        }
        state = state.copy(
            quality = decision.nextPreset.toStreamQualityConfig(state.quality.audioFxOn)
                .copy(bitrateKbps = decision.nextBitrateKbps),
            wanSession = currentWan.copy(
                profilePreset = decision.nextPreset,
                currentBitrateKbps = decision.nextBitrateKbps,
                estimatedSessionGb = sessionGb,
                lastRttMs = rttMs,
                jitterMs = jitterMs,
                packetLossPct = lossPct,
                sessionDurationSecs = elapsedSecs,
                tunnelState = nextTunnel,
                dataCapWarning = decision.capWarning,
                statusMessage = if (severeDegradation) WanTunnelState.INSUFFICIENT_QUALITY.statusMessage() else currentWan.statusMessage
            ),
            diagnostic = decision.reason
        )
        state
    }

    fun updateWanDataLimits(
        maxMobileBitrateKbps: Int,
        mobileDataCapGb: Double
    ): GamingUiSnapshot = synchronized(lock) {
        val boundedBitrate = maxMobileBitrateKbps.coerceIn(1_500, 30_000)
        val boundedCap = mobileDataCapGb.coerceIn(0.2, 50.0)
        val currentWan = state.wanSession
        val effectiveBitrate = if (currentWan.overlayReadiness.isMeteredMobileData) {
            currentWan.currentBitrateKbps.coerceAtMost(boundedBitrate)
        } else {
            currentWan.currentBitrateKbps
        }
        state = state.copy(
            wanSession = currentWan.copy(
                maxMobileBitrateKbps = boundedBitrate,
                mobileDataCapGb = boundedCap,
                currentBitrateKbps = effectiveBitrate
            ),
            diagnostic = "Updated WAN mobile limits: max=${boundedBitrate / 1000.0} Mbps, cap=$boundedCap GB."
        )
        state
    }

    fun reconnectWanRemote(): GamingUiSnapshot {
        synchronized(lock) {
            state = state.copy(
                wanSession = state.wanSession.copy(
                    tunnelState = WanTunnelState.RECONNECTING,
                    statusMessage = WanTunnelState.RECONNECTING.statusMessage()
                )
            )
        }
        val refreshed = refreshWanControlPlaneStatus()
        val overlayIp = refreshed.wanSession.hostOverlayIp
        val peerKey = refreshed.wanSession.peerPublicKey.ifBlank { null }
        if (refreshed.wanSession.transportMode == StreamingTransportMode.SECURE_WAN_INTERNET &&
            overlayIp.isNotBlank() &&
            refreshed.wanSession.remoteAccessAuthorized
        ) {
            return authorizeAndLaunchWanDesktop(overlayIp, peerKey)
        }
        return refreshed
    }

    fun disconnectWanRemote(): GamingUiSnapshot {
        val (cfg, tok) = synchronized(lock) { cpEndpointConfig to cpSessionToken }
        if (cfg != null && !tok.isNullOrBlank()) {
            controlPlaneClient.disconnectWanSession(cfg, tok)
        }
        return synchronized(lock) {
            state = state.copy(
                activeStreamPackage = null,
                wanSession = state.wanSession.copy(
                    tunnelState = WanTunnelState.DISCONNECTED,
                    routeType = WanRouteType.UNREACHABLE,
                    remoteAccessAuthorized = false,
                    statusMessage = WanTunnelState.DISCONNECTED.statusMessage()
                ),
                diagnostic = WanTunnelState.DISCONNECTED.statusMessage()
            )
            state
        }
    }

    private fun parseWanRouteType(raw: String): WanRouteType = when (raw.trim().lowercase()) {
        "direct_peer_to_peer", "direct" -> WanRouteType.DIRECT_PEER_TO_PEER
        "peer_relay" -> WanRouteType.PEER_RELAY
        "encrypted_relay", "relay" -> WanRouteType.ENCRYPTED_RELAY
        else -> WanRouteType.UNREACHABLE
    }
}
