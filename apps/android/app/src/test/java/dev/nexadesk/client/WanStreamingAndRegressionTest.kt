package dev.nexadesk.client

import dev.nexadesk.client.discovery.HostAddressValidation
import dev.nexadesk.client.model.ClientSessionState
import dev.nexadesk.client.model.EngineMode
import dev.nexadesk.client.protocol.ClientCertificateBuilder
import dev.nexadesk.client.protocol.ControlPlaneApiClient
import dev.nexadesk.client.protocol.ControlPlaneResult
import dev.nexadesk.client.protocol.HttpCallResult
import dev.nexadesk.client.protocol.SunshineAppEntry
import dev.nexadesk.client.protocol.SunshineCrypto
import dev.nexadesk.client.protocol.SunshineHttpTransport
import dev.nexadesk.client.security.ClientIdentityMaterial
import dev.nexadesk.client.security.JvmAesGcmCipher
import dev.nexadesk.client.security.PersistentKeystoreVault
import dev.nexadesk.client.security.TrustedHostRecord
import dev.nexadesk.client.session.AndroidGamingCoordinator
import dev.nexadesk.client.streaming.GamingStreamLauncher
import dev.nexadesk.client.streaming.MoonlightEngineAvailability
import dev.nexadesk.client.streaming.StreamLaunchResult
import dev.nexadesk.client.wan.AndroidOverlayReadiness
import dev.nexadesk.client.wan.StreamingTransportMode
import dev.nexadesk.client.wan.WanProfilePreset
import dev.nexadesk.client.wan.WanRemoteManager
import dev.nexadesk.client.wan.WanRouteType
import dev.nexadesk.client.wan.WanTunnelState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.security.cert.X509Certificate
import java.util.Base64

class WanStreamingAndRegressionTest {
    @Rule
    @JvmField
    val tempFolder = TemporaryFolder()

    private class FakeSunshineTransport(
        var reachableIps: Set<String> = setOf("192.168.1.50", "100.88.10.10"),
        var pairedFlag: String = "1",
        var hostState: String = "SUNSHINE_SERVER_FREE",
        var currentGame: Int = 0
    ) : SunshineHttpTransport {
        override fun httpGet(ip: String, port: Int, pathAndQuery: String, readTimeoutMs: Int): HttpCallResult {
            if (ip !in reachableIps) return HttpCallResult.Failure("Connection timed out for $ip:$port")
            if (pathAndQuery.startsWith("/serverinfo")) {
                return HttpCallResult.Success(
                    body = """
                    <root status_code="200">
                      <hostname>NexaDesk-WinHost</hostname>
                      <appversion>7.1.431.0</appversion>
                      <uniqueid>WINHOST-UNIQ-8899</uniqueid>
                      <state>$hostState</state>
                      <currentgame>$currentGame</currentgame>
                      <HttpsPort>47984</HttpsPort>
                      <ExternalPort>47989</ExternalPort>
                      <mac>AA:BB:CC:DD:EE:FF</mac>
                      <PairStatus>$pairedFlag</PairStatus>
                      <MaxLumaPixelsHEVC>0</MaxLumaPixelsHEVC>
                    </root>
                    """.trimIndent(),
                    elapsedMs = 8L
                )
            }
            return HttpCallResult.Failure("Unexpected HTTP GET $pathAndQuery")
        }

        override fun httpsGet(
            ip: String,
            httpsPort: Int,
            pathAndQuery: String,
            identity: ClientIdentityMaterial,
            pinnedServerCert: X509Certificate,
            readTimeoutMs: Int
        ): HttpCallResult {
            if (ip !in reachableIps) return HttpCallResult.Failure("HTTPS unreachable for $ip")
            if (pathAndQuery.startsWith("/serverinfo")) {
                return httpGet(ip, 47989, pathAndQuery, readTimeoutMs)
            }
            if (pathAndQuery.startsWith("/applist")) {
                return HttpCallResult.Success(
                    body = """
                    <root status_code="200">
                      <App>
                        <ID>101</ID>
                        <AppTitle>Desktop</AppTitle>
                        <IsHdrSupported>0</IsHdrSupported>
                      </App>
                      <App>
                        <ID>202</ID>
                        <AppTitle>The Last of Us Part I</AppTitle>
                        <IsHdrSupported>1</IsHdrSupported>
                      </App>
                    </root>
                    """.trimIndent(),
                    elapsedMs = 10L
                )
            }
            return HttpCallResult.Failure("Unexpected HTTPS GET $pathAndQuery")
        }
    }

    private class RecordingStreamLauncher : GamingStreamLauncher {
        var lastLaunchedHost: TrustedHostRecord? = null
        var lastLaunchedApp: SunshineAppEntry? = null
        var launchCount: Int = 0

        override fun probeEngine() = MoonlightEngineAvailability(
            installed = true,
            packageName = "com.limelight",
            versionName = "12.2",
            hasShortcutTrampoline = true
        )

        override fun launchGameStream(host: TrustedHostRecord, app: SunshineAppEntry): StreamLaunchResult {
            launchCount += 1
            lastLaunchedHost = host
            lastLaunchedApp = app
            return StreamLaunchResult.HandoffDispatched(
                targetPackage = "com.limelight",
                appTitle = app.title
            )
        }
    }

    private fun seedTrustedHost(vault: PersistentKeystoreVault, ip: String): TrustedHostRecord {
        val hostIdentity = ClientCertificateBuilder.generateRsa2048SelfSigned("host-$ip")
        val rec = TrustedHostRecord(
            hostId = "WINHOST-UNIQ-8899",
            uniqueId = "WINHOST-UNIQ-8899",
            displayName = "NexaDesk-WinHost",
            ipAddress = ip,
            httpPort = 47989,
            httpsPort = 47984,
            serverCertDerB64 = Base64.getEncoder().encodeToString(hostIdentity.certificate.encoded),
            serverCertSha256 = SunshineCrypto.certificateSha256Hex(hostIdentity.certificate),
            pairedAtEpochSecs = 1_700_000_000L,
            lastSeenEpochSecs = 1_700_000_000L,
            revoked = false
        )
        vault.saveTrustedHost(rec)
        return rec
    }

    @Test
    fun offlineUsbAndLocalWifiModesWorkWithoutInternetAndStayIsolatedFromWan() {
        val vault = PersistentKeystoreVault(tempFolder.newFile("offline_vault.dat"), JvmAesGcmCipher(ByteArray(32) { 3 }))
        val transport = FakeSunshineTransport(reachableIps = setOf("192.168.1.50"))
        val launcher = RecordingStreamLauncher()
        seedTrustedHost(vault, "192.168.1.50")

        val coordinator = AndroidGamingCoordinator(
            vault = vault,
            transport = transport,
            streamLauncher = launcher,
            streamPollMaxAttempts = 1,
            streamPollIntervalMs = 0L,
            revertToReadyOnPollTimeout = false
        )

        // Both USB Wired and Local Wi-Fi MUST work offline without Internet
        assertTrue(StreamingTransportMode.USB_WIRED.worksOfflineWithoutInternet())
        assertTrue(StreamingTransportMode.LOCAL_WIFI.worksOfflineWithoutInternet())
        assertFalse(StreamingTransportMode.SECURE_WAN_INTERNET.worksOfflineWithoutInternet())

        val usbSnap = coordinator.selectTransportMode(StreamingTransportMode.USB_WIRED)
        assertEquals(StreamingTransportMode.USB_WIRED, usbSnap.wanSession.transportMode)
        assertEquals(WanTunnelState.DISABLED, usbSnap.wanSession.tunnelState)

        val wifiSnap = coordinator.selectTransportMode(StreamingTransportMode.LOCAL_WIFI)
        assertEquals(StreamingTransportMode.LOCAL_WIFI, wifiSnap.wanSession.transportMode)
        assertEquals(WanTunnelState.DISABLED, wifiSnap.wanSession.tunnelState)

        // Probe & sync offline LAN host over Local Wi-Fi (no Internet, no Control Plane WAN call)
        val syncSnap = coordinator.connectAndSyncTrustedHost("WINHOST-UNIQ-8899")
        assertEquals(ClientSessionState.READY, syncSnap.sessionState)
        assertEquals(2, syncSnap.apps.size)

        // Launch Gaming stream on LAN offline cleanly
        transport.hostState = "SUNSHINE_SERVER_BUSY"
        transport.currentGame = 202
        coordinator.selectApp("202")
        val launchSnap = coordinator.requestMode(EngineMode.GAMING)
        assertEquals(1, launcher.launchCount)
        assertEquals("192.168.1.50", launcher.lastLaunchedHost?.ipAddress)
        assertEquals(WanTunnelState.DISABLED, launchSnap.wanSession.tunnelState)
    }

    @Test
    fun wanSecurityValidationBitrateFormulaAndAdaptiveMobileDataStepdown() {
        // Formula: Estimated GB/hour = Bitrate in Mbps * 0.45
        assertEquals(1.35, WanRemoteManager.estimatedGbPerHour(3_000), 0.001)
        assertEquals(2.25, WanRemoteManager.estimatedGbPerHour(5_000), 0.001)
        assertEquals(4.5, WanRemoteManager.estimatedGbPerHour(10_000), 0.001)
        assertEquals(1.125, WanRemoteManager.estimatedSessionGb(5_000, 1_800), 0.001)

        // Overlay CGNAT 100.64.0.0/10 AND Tailscale/WireGuard IPv6 ULA fd00::/8 strict validation
        assertTrue(WanRemoteManager.validateOverlayIp("8.8.8.8") is HostAddressValidation.Invalid)
        assertTrue(WanRemoteManager.validateOverlayIp("192.168.1.10") is HostAddressValidation.Invalid)
        assertTrue(WanRemoteManager.validateOverlayIp("100.63.0.1") is HostAddressValidation.Invalid)
        assertTrue(WanRemoteManager.validateOverlayIp("2001:4860:4860::8888") is HostAddressValidation.Invalid)
        assertTrue(WanRemoteManager.validateOverlayIp("fe80::1") is HostAddressValidation.Invalid)
        assertTrue(WanRemoteManager.validateOverlayIp("100.64.0.1") is HostAddressValidation.Valid)
        assertTrue(WanRemoteManager.validateOverlayIp("100.88.10.10") is HostAddressValidation.Valid)
        assertTrue(WanRemoteManager.validateOverlayIp("100.127.255.254") is HostAddressValidation.Valid)
        assertTrue(WanRemoteManager.validateOverlayIp("fd7a:115c:a1e0::42") is HostAddressValidation.Valid)

        assertTrue(WanRemoteManager.isValidPeerPublicKey("nodekey:0123456789abcdef0123456789abcdef"))
        assertFalse(WanRemoteManager.isValidPeerPublicKey("bad"))

        // Desktop app resolution
        val resolved = WanRemoteManager.resolveDesktopAppEntry(
            listOf(
                SunshineAppEntry("10", "Steam Big Picture", false),
                SunshineAppEntry("1", "Desktop", false)
            )
        )
        assertNotNull(resolved)
        assertEquals("1", resolved?.id)
        assertEquals("Desktop", resolved?.title)

        // Metered mobile data cap & adaptive stepdown inside coordinator
        val vault = PersistentKeystoreVault(tempFolder.newFile("adapt_vault.dat"), JvmAesGcmCipher(ByteArray(32) { 4 }))
        val coord = AndroidGamingCoordinator(
            vault = vault,
            transport = FakeSunshineTransport(),
            streamLauncher = RecordingStreamLauncher()
        )
        coord.updateOverlayReadiness(
            AndroidOverlayReadiness(
                vpnPermissionGranted = false,
                overlayInterfaceActive = false,
                isMeteredMobileData = true,
                clientInternetAvailable = true
            )
        )
        val highAttempt = coord.selectWanProfile(WanProfilePreset.HIGH_QUALITY)
        assertEquals(8_000, highAttempt.wanSession.currentBitrateKbps)
        assertNotNull(highAttempt.wanSession.dataCapWarning)

        val step1 = coord.applyWanNetworkMetrics(
            rttMs = 64.0,
            jitterMs = 28.0,
            lossPct = 1.0,
            downloadMbps = 12.0,
            elapsedSecs = 600L
        )
        assertEquals(WanProfilePreset.BALANCED, step1.wanSession.profilePreset)
        assertEquals(5_000, step1.wanSession.currentBitrateKbps)

        val step2 = coord.applyWanNetworkMetrics(
            rttMs = 110.0,
            jitterMs = 55.0,
            lossPct = 6.0,
            downloadMbps = 4.0,
            elapsedSecs = 1_200L
        )
        assertEquals(WanProfilePreset.MOBILE_SAVER, step2.wanSession.profilePreset)
        assertEquals(3_000, step2.wanSession.currentBitrateKbps)
    }

    @Test
    fun wanRealTlsControlPlaneEnforcesDisabledByDefaultOverlayReachabilityAndRevocation() {
        LocalControlPlaneTlsTestServer().use { server ->
            val vault = PersistentKeystoreVault(tempFolder.newFile("wan_tls_vault.dat"), JvmAesGcmCipher(ByteArray(32) { 9 }))
            val transport = FakeSunshineTransport(reachableIps = setOf("100.88.10.10"))
            val launcher = RecordingStreamLauncher()
            seedTrustedHost(vault, "100.88.10.10")

            val coord = AndroidGamingCoordinator(
                vault = vault,
                transport = transport,
                streamLauncher = launcher
            )
            val pairingUri = server.issueChallenge("chg-wan-e2e", "246810")
            val paired = coord.pairWithControlPlaneQr(
                pairingUri = pairingUri,
                pairingPin = "246810",
                port = server.port,
                deviceName = "Moto-G34-MobileData",
                allowLoopbackForTests = true
            )
            assertTrue(paired.controlPlaneHasToken)
            coord.selectTransportMode(StreamingTransportMode.SECURE_WAN_INTERNET)

            // 1. Remote WAN access disabled by default -> denied honestly (no fake Connected)
            val statusDisabled = coord.refreshWanControlPlaneStatus()
            assertFalse(statusDisabled.wanSession.remoteAccessAuthorized)
            assertEquals(WanTunnelState.DISABLED, statusDisabled.wanSession.tunnelState)

            val blockedDefault = coord.authorizeAndLaunchWanDesktop("100.88.10.10")
            assertFalse(blockedDefault.wanSession.remoteAccessAuthorized)
            assertEquals(0, launcher.launchCount)

            // 2. Owner enables remote WAN access, raw public IP still rejected
            server.wanRemoteAccessEnabled = true
            val rejectedPublic = coord.authorizeAndLaunchWanDesktop("203.0.113.44")
            assertEquals(WanTunnelState.ERROR, rejectedPublic.wanSession.tunnelState)
            assertEquals(0, launcher.launchCount)

            // 3. Unreachable overlay Sunshine host must NOT show connected
            transport.reachableIps = emptySet()
            val unreachableSnap = coord.authorizeAndLaunchWanDesktop("100.88.10.10")
            assertEquals(WanTunnelState.ERROR, unreachableSnap.wanSession.tunnelState)
            assertEquals(WanRouteType.UNREACHABLE, unreachableSnap.wanSession.routeType)
            assertEquals(0, launcher.launchCount)

            // 4. Reachable overlay host + valid Peer PublicKey + Desktop app launches cleanly
            transport.reachableIps = setOf("100.88.10.10", "fd7a:115c:a1e0::42")
            val validPeerKey = "nodekey:0123456789abcdef0123456789abcdef"
            val badKeySnap = coord.authorizeAndLaunchWanDesktop("100.88.10.10", "bad")
            assertEquals(WanTunnelState.ERROR, badKeySnap.wanSession.tunnelState)
            assertEquals(0, launcher.launchCount)

            val launched = coord.authorizeAndLaunchWanDesktop("100.88.10.10", validPeerKey)
            assertEquals(WanTunnelState.CONNECTED_RELAYED, launched.wanSession.tunnelState)
            assertEquals(WanRouteType.PEER_RELAY, launched.wanSession.routeType)
            assertTrue(launched.wanSession.peerIdentityVerified)
            assertEquals(1, launcher.launchCount)
            assertEquals("Desktop", launcher.lastLaunchedApp?.title)
            assertEquals("100.88.10.10", launcher.lastLaunchedHost?.ipAddress)

            // 4b. Reconnect & IPv6 overlay peer flow
            coord.updateWanDataLimits(4_000, 1.5)
            val reconnected = coord.reconnectWanRemote()
            assertEquals(WanTunnelState.CONNECTED_RELAYED, reconnected.wanSession.tunnelState)
            assertEquals(2, launcher.launchCount)

            val v6Launched = coord.authorizeAndLaunchWanDesktop("fd7a:115c:a1e0::42", validPeerKey)
            assertEquals(WanTunnelState.CONNECTED_RELAYED, v6Launched.wanSession.tunnelState)
            assertEquals(3, launcher.launchCount)
            assertEquals("fd7a:115c:a1e0::42", launcher.lastLaunchedHost?.ipAddress)

            // 5. Disconnect stops session safely across Control Plane /api/v1/wan/disconnect
            val stopped = coord.disconnectWanRemote()
            assertEquals(WanTunnelState.DISCONNECTED, stopped.wanSession.tunnelState)
            assertNull(stopped.activeStreamPackage)

            // 6. Revoked device is locked out of WAN authorization immediately
            val cfg = dev.nexadesk.client.protocol.ControlPlaneEndpointConfig(
                hostIp = "127.0.0.1",
                port = server.port,
                expectedCertSha256Hex = server.certSha256Hex,
                allowLoopbackForTests = true
            )
            val revokeRes = ControlPlaneApiClient().revokeDevice(
                cfg,
                server.adminToken,
                "android-${paired.clientUniqueIdHex}"
            )
            assertTrue(revokeRes is ControlPlaneResult.Success)
            val revokedAttempt = coord.authorizeAndLaunchWanDesktop("100.88.10.10")
            assertEquals(WanTunnelState.DISABLED, revokedAttempt.wanSession.tunnelState)
            assertFalse(revokedAttempt.wanSession.remoteAccessAuthorized)
            assertEquals(3, launcher.launchCount)
        }
    }
}
