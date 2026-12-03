package dev.nexadesk.client

import dev.nexadesk.client.discovery.DiscoveredHost
import dev.nexadesk.client.discovery.DiscoverySource
import dev.nexadesk.client.discovery.HostOnlineState
import dev.nexadesk.client.model.ClientSessionState
import dev.nexadesk.client.model.EngineMode
import dev.nexadesk.client.model.StreamQualityConfig
import dev.nexadesk.client.protocol.ClientCertificateBuilder
import dev.nexadesk.client.protocol.HttpCallResult
import dev.nexadesk.client.protocol.SunshineAppEntry
import dev.nexadesk.client.protocol.SunshineCrypto
import dev.nexadesk.client.protocol.SunshineHttpTransport
import dev.nexadesk.client.protocol.SunshineXmlParser
import dev.nexadesk.client.security.ClientIdentityMaterial
import dev.nexadesk.client.security.JvmAesGcmCipher
import dev.nexadesk.client.security.PersistentKeystoreVault
import dev.nexadesk.client.security.TrustedHostRecord
import dev.nexadesk.client.security.VaultIntegrityException
import dev.nexadesk.client.session.AndroidGamingCoordinator
import dev.nexadesk.client.streaming.GamingStreamLauncher
import dev.nexadesk.client.streaming.MoonlightEngineAvailability
import dev.nexadesk.client.streaming.StreamLaunchResult
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.net.URLDecoder
import java.security.cert.X509Certificate

/**
 * In-process GameStream HTTP/HTTPS server double performing REAL GameStream pairing crypto:
 * AES-128-ECB, SHA-256, RSA-2048 X.509 signatures, pinned cert mutual-TLS check, /serverinfo, /applist, /cancel, /unpair.
 */
private class FakeSunshineHostProtocolTransport(
    private val hostPin: String,
    private val uniqueId: String = "host-uuid-1234",
    private val hostname: String = "DESKTOP-IRV97TL"
) : SunshineHttpTransport {
    var serverIdentity = ClientCertificateBuilder.generateRsa2048SelfSigned(hostname)
    var serverBusyGameId: Int = 0
    var simulateOffline: Boolean = false
    var busyAfterHttpsServerInfoPolls: Int? = null
    var httpsServerInfoPollCount: Int = 0
    var failApplistWith: String? = null
    var overrideChallengeResponseHex: String? = null
    val unpairCalls = mutableListOf<String>()
    val cancelCalls = mutableListOf<String>()
    var pairedClientCertSha256: String? = null

    private var aesKey: ByteArray? = null
    private var clientCert: X509Certificate? = null
    private var lastClientChallenge: ByteArray? = null
    private var lastServerChallenge: ByteArray? = null
    private var serverSecret: ByteArray? = null
    private var clientSecret: ByteArray? = null

    private fun parseQuery(pathAndQuery: String): Map<String, String> {
        val q = pathAndQuery.substringAfter('?', "")
        if (q.isEmpty()) return emptyMap()
        return q.split('&').mapNotNull { part ->
            val k = part.substringBefore('=')
            val v = part.substringAfter('=', "")
            if (k.isBlank()) null else k to URLDecoder.decode(v, "UTF-8")
        }.toMap()
    }

    override fun httpGet(ip: String, port: Int, pathAndQuery: String, readTimeoutMs: Int): HttpCallResult {
        if (simulateOffline) return HttpCallResult.Failure("Connection refused at $ip:$port")
        val path = pathAndQuery.substringBefore('?')
        val params = parseQuery(pathAndQuery)

        if (path == "/serverinfo") {
            val state = if (serverBusyGameId > 0) "SUNSHINE_SERVER_BUSY" else "SUNSHINE_SERVER_FREE"
            val pairedInt = if (pairedClientCertSha256 != null) 1 else 0
            val xml = """
                <root status_code="200">
                  <hostname>$hostname</hostname>
                  <appversion>7.1.431.0</appversion>
                  <uniqueid>$uniqueId</uniqueid>
                  <HttpsPort>47984</HttpsPort>
                  <ExternalPort>47989</ExternalPort>
                  <mac>AA:BB:CC:DD:EE:FF</mac>
                  <MaxLumaPixelsHEVC>1869449984</MaxLumaPixelsHEVC>
                  <state>$state</state>
                  <currentgame>$serverBusyGameId</currentgame>
                  <PairStatus>$pairedInt</PairStatus>
                </root>
            """.trimIndent()
            return HttpCallResult.Success(xml, 5L)
        }

        if (path == "/unpair") {
            unpairCalls.add(pathAndQuery)
            pairedClientCertSha256 = null
            return HttpCallResult.Success("<root status_code=\"200\"><paired>0</paired></root>", 2L)
        }

        if (path == "/pair") {
            val phrase = params["phrase"]
            if (phrase == "getservercert") {
                val salt = SunshineCrypto.hexToBytes(params["salt"] ?: "")
                val rawClientHexPem = params["clientcert"] ?: ""
                clientCert = SunshineCrypto.extractPlainCertFromHexOrPem(rawClientHexPem)
                    ?: return HttpCallResult.Success("<root status_code=\"200\"><paired>0</paired></root>", 3L)
                aesKey = SunshineCrypto.derivePairingAesKey(7, salt, hostPin)
                val serverHexPem = SunshineCrypto.encodeX509AsHexPem(serverIdentity.certificate)
                return HttpCallResult.Success(
                    "<root status_code=\"200\"><paired>1</paired><plaincert>$serverHexPem</plaincert></root>",
                    8L
                )
            }

            val ccHex = params["clientchallenge"]
            if (ccHex != null) {
                val key = aesKey!!
                lastClientChallenge = SunshineCrypto.aesEcbZeroPadDecrypt(SunshineCrypto.hexToBytes(ccHex), key)
                val sSecret = SunshineCrypto.generateRandomBytes(16).also { serverSecret = it }
                val sChall = SunshineCrypto.generateRandomBytes(16).also { lastServerChallenge = it }
                val sRespHash = SunshineCrypto.sha256(lastClientChallenge!! + serverIdentity.certificate.signature + sSecret)
                val enc = SunshineCrypto.aesEcbZeroPadEncrypt(sRespHash + sChall, key)
                val encHex = overrideChallengeResponseHex ?: SunshineCrypto.bytesToHex(enc)
                return HttpCallResult.Success(
                    "<root status_code=\"200\"><paired>1</paired><challengeresponse>$encHex</challengeresponse></root>",
                    5L
                )
            }

            val scrHex = params["serverchallengeresp"]
            if (scrHex != null) {
                val sig = SunshineCrypto.signDataSha256Rsa(serverSecret!!, serverIdentity.keyPair.private)
                val pairingSecret = serverSecret!! + sig
                return HttpCallResult.Success(
                    "<root status_code=\"200\"><paired>1</paired><pairingsecret>${SunshineCrypto.bytesToHex(pairingSecret)}</pairingsecret></root>",
                    4L
                )
            }

            val cpsHex = params["clientpairingsecret"]
            if (cpsHex != null) {
                val raw = SunshineCrypto.hexToBytes(cpsHex)
                val cSecret = raw.copyOfRange(0, 16).also { clientSecret = it }
                val cSig = raw.copyOfRange(16, raw.size)
                val ok = SunshineCrypto.verifySignature(cSecret, cSig, clientCert!!)
                return HttpCallResult.Success("<root status_code=\"200\"><paired>${if (ok) 1 else 0}</paired></root>", 4L)
            }
        }

        return HttpCallResult.Failure("Unhandled path: $pathAndQuery")
    }

    override fun httpsGet(
        ip: String,
        httpsPort: Int,
        pathAndQuery: String,
        identity: ClientIdentityMaterial,
        pinnedServerCert: X509Certificate,
        readTimeoutMs: Int
    ): HttpCallResult {
        if (simulateOffline) return HttpCallResult.Failure("TLS timeout at $ip:$httpsPort")
        if (!SunshineCrypto.verifyPinnedServerCert(arrayOf(serverIdentity.certificate), pinnedServerCert)) {
            return HttpCallResult.Failure("Certificate mismatch", isCertificateError = true)
        }
        val path = pathAndQuery.substringBefore('?')
        val params = parseQuery(pathAndQuery)

        if (path == "/pair" && params["phrase"] == "pairchallenge") {
            pairedClientCertSha256 = SunshineCrypto.certificateSha256Hex(identity.decodeCertificate())
            return HttpCallResult.Success("<root status_code=\"200\"><paired>1</paired></root>", 6L)
        }
        if (path == "/serverinfo") {
            httpsServerInfoPollCount += 1
            val threshold = busyAfterHttpsServerInfoPolls
            if (threshold != null && httpsServerInfoPollCount >= threshold && serverBusyGameId == 0) {
                serverBusyGameId = 142981234
            }
            return httpGet(ip, httpsPort, pathAndQuery, readTimeoutMs)
        }
        if (path == "/applist") {
            failApplistWith?.let { return HttpCallResult.Failure(it) }
            val xml = """
                <root status_code="200">
                  <App><ID>881448767</ID><AppTitle>Desktop</AppTitle><IsHdrSupported>0</IsHdrSupported></App>
                  <App><ID>142981234</ID><AppTitle>The Last of Us Part I</AppTitle><IsHdrSupported>1</IsHdrSupported></App>
                </root>
            """.trimIndent()
            return HttpCallResult.Success(xml, 7L)
        }
        if (path == "/cancel") {
            cancelCalls.add(pathAndQuery)
            serverBusyGameId = 0
            return HttpCallResult.Success("<root status_code=\"200\"><cancel>1</cancel></root>", 4L)
        }
        if (path == "/unpair") {
            unpairCalls.add(pathAndQuery)
            pairedClientCertSha256 = null
            return HttpCallResult.Success("<root status_code=\"200\"><paired>0</paired></root>", 3L)
        }
        return HttpCallResult.Failure("Unknown HTTPS endpoint: $path")
    }
}

private class FakeMoonlightLauncher(
    var installed: Boolean = true
) : GamingStreamLauncher {
    val launched = mutableListOf<Pair<TrustedHostRecord, SunshineAppEntry>>()

    override fun probeEngine(): MoonlightEngineAvailability =
        if (installed) {
            MoonlightEngineAvailability(true, "com.limelight.debug", "12.2-nexadesk", true)
        } else {
            MoonlightEngineAvailability(false, null, null, false)
        }

    override fun launchGameStream(host: TrustedHostRecord, app: SunshineAppEntry): StreamLaunchResult {
        if (!installed) {
            return StreamLaunchResult.EngineMissing("Moonlight Android missing on device")
        }
        launched.add(host to app)
        return StreamLaunchResult.HandoffDispatched("com.limelight.debug", app.title)
    }
}

class RealSunshineIntegrationTest {
    @Rule
    @JvmField
    val tempFolder = TemporaryFolder()

    private fun newCipher(): JvmAesGcmCipher =
        JvmAesGcmCipher(ByteArray(32) { (it * 7 + 3).toByte() })

    @Test
    fun persistentVaultEncryptsOnDiskReloadsIdentityAndRejectsTampering() {
        val file = File(tempFolder.root, "nexadesk.vault")
        val cipher = newCipher()
        val vault1 = PersistentKeystoreVault(file, cipher)
        val id1 = vault1.getOrCreateClientIdentity()

        val serverCert = ClientCertificateBuilder.generateRsa2048SelfSigned("WinHost").certificate
        vault1.saveTrustedHost(
            TrustedHostRecord(
                hostId = "win-1",
                uniqueId = "win-1",
                displayName = "DESKTOP-IRV97TL",
                ipAddress = "10.227.248.12",
                httpPort = 47989,
                httpsPort = 47984,
                serverCertDerB64 = java.util.Base64.getEncoder().encodeToString(serverCert.encoded),
                serverCertSha256 = SunshineCrypto.certificateSha256Hex(serverCert),
                pairedAtEpochSecs = 1000L,
                lastSeenEpochSecs = 1005L
            )
        )

        val rawBytes = file.readBytes()
        assertFalse("Vault file must NOT contain plaintext hostnames", String(rawBytes).contains("DESKTOP-IRV97TL"))
        assertFalse("Vault file must NOT contain plaintext uniqueId", String(rawBytes).contains(id1.uniqueIdHex))

        // Reload fresh Vault instance from disk.
        val vault2 = PersistentKeystoreVault(file, cipher)
        assertEquals(id1.uniqueIdHex, vault2.getOrCreateClientIdentity().uniqueIdHex)
        assertEquals(1, vault2.listTrustedHosts().size)

        // Revocation persists across reloads.
        assertTrue(vault2.revokeAndRemoveHost("win-1"))
        val vault3 = PersistentKeystoreVault(file, cipher)
        assertTrue(vault3.listTrustedHosts().isEmpty())

        // Re-save and flip one ciphertext byte -> must throw VaultIntegrityException.
        vault3.saveTrustedHost(
            TrustedHostRecord(
                hostId = "win-1",
                uniqueId = "win-1",
                displayName = "DESKTOP-IRV97TL",
                ipAddress = "10.227.248.12",
                httpPort = 47989,
                httpsPort = 47984,
                serverCertDerB64 = java.util.Base64.getEncoder().encodeToString(serverCert.encoded),
                serverCertSha256 = SunshineCrypto.certificateSha256Hex(serverCert),
                pairedAtEpochSecs = 1000L,
                lastSeenEpochSecs = 1005L
            )
        )
        val tampered = file.readBytes()
        tampered[tampered.lastIndex] = (tampered.last().toInt() xor 0xFF).toByte()
        file.writeBytes(tampered)

        var threw = false
        try {
            PersistentKeystoreVault(file, cipher)
        } catch (_: VaultIntegrityException) {
            threw = true
        }
        assertTrue("Tampered ciphertext must trigger VaultIntegrityException", threw)
    }

    @Test
    fun xxeDoctypePayloadsRejectedBySunshineXmlParser() {
        val maliciousXml = """
            <!DOCTYPE root [ <!ENTITY xxe SYSTEM "file:///etc/passwd"> ]>
            <root status_code="200"><hostname>&xxe;</hostname><uniqueid>abc</uniqueid></root>
        """.trimIndent()
        assertNull("DTD/XXE XML payload must be rejected", SunshineXmlParser.parseServerInfo(maliciousXml))
    }

    @Test
    fun realEndToEndDiscoveryPairingStreamConfirmationBackgroundAndUnpairLifecycle() {
        val file = File(tempFolder.root, "session.vault")
        val transport = FakeSunshineHostProtocolTransport(hostPin = "4829")
        val launcher = FakeMoonlightLauncher(installed = true)
        val vault = PersistentKeystoreVault(file, newCipher())
        val coordinator = AndroidGamingCoordinator(vault, transport, launcher)

        // 1. Offline probe marks host OFFLINE rather than fabricating ONLINE.
        transport.simulateOffline = true
        val offlineSnap = coordinator.addManualHostAndProbe("10.227.248.12")
        assertEquals(HostOnlineState.OFFLINE, offlineSnap.hosts.single().onlineState)

        // 2. Online probe discovers hostname + uniqueId without duplicate entries.
        transport.simulateOffline = false
        val onlineSnap = coordinator.addManualHostAndProbe("10.227.248.12")
        assertEquals(1, onlineSnap.hosts.size)
        assertEquals(HostOnlineState.ONLINE, onlineSnap.hosts.single().onlineState)
        assertFalse(onlineSnap.hosts.single().isPaired)

        // 3. Wrong PIN must reject pairing and leave vault empty.
        val wrongPin = coordinator.pairHost(onlineSnap.hosts.single(), explicitPin4 = "0000")
        assertEquals(ClientSessionState.ERROR, wrongPin.sessionState)
        assertTrue(vault.listTrustedHosts().isEmpty())

        // 4. Correct PIN pairs with pinned server cert, fetches /applist, and transitions to READY.
        val pairedSnap = coordinator.pairHost(onlineSnap.hosts.single(), explicitPin4 = "4829")
        assertEquals(ClientSessionState.READY, pairedSnap.sessionState)
        assertEquals(2, pairedSnap.apps.size)
        assertEquals(1, vault.listTrustedHosts().size)

        // 5. Desktop live launch stays strictly disabled/gated.
        val desktopBlocked = coordinator.requestMode(EngineMode.DESKTOP)
        assertEquals(ClientSessionState.READY, desktopBlocked.sessionState)

        // 6. Start Gaming launches native Moonlight ShortcutTrampoline, stays STARTING_GAMING while host is FREE.
        val starting = coordinator.requestMode(EngineMode.GAMING)
        assertEquals(1, launcher.launched.size)
        assertEquals(ClientSessionState.STARTING_GAMING, starting.sessionState)

        // 7. Only when host /serverinfo confirms active stream does state enter GAMING_ACTIVE.
        transport.serverBusyGameId = 142981234
        val active = coordinator.pollHostStreamActivation("host-uuid-1234")
        assertEquals(ClientSessionState.GAMING_ACTIVE, active.sessionState)

        // 8. Background transitions to RECONNECTING, Resume restores GAMING_ACTIVE if host still busy.
        val bg = coordinator.onAppBackgrounded()
        assertEquals(ClientSessionState.RECONNECTING, bg.sessionState)
        val resumed = coordinator.onAppResumed()
        assertEquals(ClientSessionState.GAMING_ACTIVE, resumed.sessionState)

        // 9. Stop sends HTTPS /cancel and moves back to READY.
        val stopped = coordinator.stopGamingStream()
        assertEquals(ClientSessionState.READY, stopped.sessionState)
        assertEquals(1, transport.cancelCalls.size)

        // 10. Revoke unpairs from host and wipes vault credential.
        val revoked = coordinator.unpairAndRevoke("host-uuid-1234")
        assertEquals(ClientSessionState.DISCONNECTED, revoked.sessionState)
        assertTrue(vault.listTrustedHosts().isEmpty())
        assertTrue(transport.unpairCalls.isNotEmpty())
    }

    @Test
    fun hostCertificateFingerprintChangeBlockedAsMitmMismatch() {
        val file = File(tempFolder.root, "mitm.vault")
        val transport = FakeSunshineHostProtocolTransport(hostPin = "7319")
        val launcher = FakeMoonlightLauncher(installed = true)
        val coordinator = AndroidGamingCoordinator(PersistentKeystoreVault(file, newCipher()), transport, launcher)

        val discovered = coordinator.addManualHostAndProbe("10.227.248.12").hosts.single()
        val paired = coordinator.pairHost(discovered, explicitPin4 = "7319")
        assertEquals(ClientSessionState.READY, paired.sessionState)

        // Swap server cert on host (MITM / unannounced host identity change).
        transport.serverIdentity = ClientCertificateBuilder.generateRsa2048SelfSigned("RogueHost")
        val syncFail = coordinator.connectAndSyncTrustedHost("host-uuid-1234")
        assertEquals(ClientSessionState.ERROR, syncFail.sessionState)

        // Re-pairing against changed fingerprint must ALSO block until user explicitly revokes first.
        val repairMitm = coordinator.pairHost(syncFail.hosts.single(), explicitPin4 = "7319")
        assertEquals(ClientSessionState.ERROR, repairMitm.sessionState)
        assertTrue(repairMitm.diagnostic.contains("SECURITY BLOCK"))
    }

    @Test
    fun missingMoonlightApkCancelsStartModeHonestlyWithoutFakingActiveStream() {
        val file = File(tempFolder.root, "no_moonlight.vault")
        val transport = FakeSunshineHostProtocolTransport(hostPin = "1122")
        val launcher = FakeMoonlightLauncher(installed = false)
        val coordinator = AndroidGamingCoordinator(PersistentKeystoreVault(file, newCipher()), transport, launcher)

        val discovered = coordinator.addManualHostAndProbe("10.227.248.12").hosts.single()
        val paired = coordinator.pairHost(discovered, explicitPin4 = "1122")
        assertEquals(ClientSessionState.READY, paired.sessionState)

        val attempt = coordinator.requestMode(EngineMode.GAMING)
        assertEquals(ClientSessionState.READY, attempt.sessionState)
        assertNotNull(attempt.diagnostic)
        assertTrue(attempt.diagnostic.contains("missing", ignoreCase = true))
    }

    @Test
    fun discoveryScanFromReadyRestoresReadyInsteadOfStrandingInDiscovering() {
        val file = File(tempFolder.root, "scan_recover.vault")
        val transport = FakeSunshineHostProtocolTransport(hostPin = "3344")
        val launcher = FakeMoonlightLauncher(installed = true)
        val coordinator = AndroidGamingCoordinator(PersistentKeystoreVault(file, newCipher()), transport, launcher)

        val discovered = coordinator.addManualHostAndProbe("10.227.248.12").hosts.single()
        val paired = coordinator.pairHost(discovered, explicitPin4 = "3344")
        assertEquals(ClientSessionState.READY, paired.sessionState)

        val scanning = coordinator.markDiscoveryStarted()
        assertEquals(ClientSessionState.DISCOVERING, scanning.sessionState)

        val finished = coordinator.markDiscoveryFinished()
        assertEquals(ClientSessionState.READY, finished.sessionState)
        assertFalse(finished.scanningLan)
    }

    @Test
    fun errorStateAllowsReconnectRecoveryWithoutContradictoryReadyDiagnostic() {
        val file = File(tempFolder.root, "error_recover.vault")
        val transport = FakeSunshineHostProtocolTransport(hostPin = "5566")
        val launcher = FakeMoonlightLauncher(installed = true)
        val coordinator = AndroidGamingCoordinator(PersistentKeystoreVault(file, newCipher()), transport, launcher)

        val discovered = coordinator.addManualHostAndProbe("10.227.248.12").hosts.single()
        val paired = coordinator.pairHost(discovered, explicitPin4 = "5566")
        assertEquals(ClientSessionState.READY, paired.sessionState)

        // Force ERROR state via auth failure (PairStatus=0)
        transport.pairedClientCertSha256 = null
        val errored = coordinator.connectAndSyncTrustedHost("host-uuid-1234")
        assertEquals(ClientSessionState.ERROR, errored.sessionState)

        // Restore pairing on host and reconnect -> must cleanly recover to READY
        transport.pairedClientCertSha256 = "restored"
        val recovered = coordinator.connectAndSyncTrustedHost("host-uuid-1234")
        assertEquals(ClientSessionState.READY, recovered.sessionState)
        assertTrue(recovered.diagnostic.contains("Authenticated TLS session ready"))
    }

    @Test
    fun boundedPollingConfirmsGamingActiveAfterDelayedHostBusyTransitionAndHandlesTimeout() {
        val file = File(tempFolder.root, "poll_retry.vault")
        val transport = FakeSunshineHostProtocolTransport(hostPin = "7788")
        val launcher = FakeMoonlightLauncher(installed = true)
        val coordinator = AndroidGamingCoordinator(
            vault = PersistentKeystoreVault(file, newCipher()),
            transport = transport,
            streamLauncher = launcher,
            streamPollMaxAttempts = 4,
            streamPollIntervalMs = 0L,
            revertToReadyOnPollTimeout = true
        )

        val discovered = coordinator.addManualHostAndProbe("10.227.248.12").hosts.single()
        coordinator.pairHost(discovered, explicitPin4 = "7788")

        // poll 1 happens during pairHost -> connectAndSyncTrustedHost!
        // Next 2 polls during requestMode stay FREE, 3rd poll in requestMode (total 4th) turns BUSY.
        transport.busyAfterHttpsServerInfoPolls = 4
        val active = coordinator.requestMode(EngineMode.GAMING)
        assertEquals(ClientSessionState.GAMING_ACTIVE, active.sessionState)

        // Stop stream, then test timeout when host stays FREE for all bounded attempts -> reverts to READY
        coordinator.stopGamingStream()
        transport.busyAfterHttpsServerInfoPolls = null
        transport.serverBusyGameId = 0
        val timedOut = coordinator.requestMode(EngineMode.GAMING)
        assertEquals(ClientSessionState.READY, timedOut.sessionState)
        assertTrue(timedOut.diagnostic.contains("timeout", ignoreCase = true) || timedOut.diagnostic.contains("not yet confirmed", ignoreCase = true))
    }

    @Test
    fun nsdDiscoveryAndManualProbeDeduplicateOrphanedPlaceholdersAndPreserveNsdSource() {
        val file = File(tempFolder.root, "dedup.vault")
        val transport = FakeSunshineHostProtocolTransport(hostPin = "9900", uniqueId = "host-uuid-1234")
        val launcher = FakeMoonlightLauncher(installed = true)
        val vault = PersistentKeystoreVault(file, newCipher())
        val coordinator = AndroidGamingCoordinator(vault, transport, launcher)

        // Pair at old IP
        val initial = coordinator.addManualHostAndProbe("10.227.248.12").hosts.single()
        coordinator.pairHost(initial, explicitPin4 = "9900")

        // Simulate IP change discovered via NSD at a new IP for same uniqueId
        val nsdNew = DiscoveredHost(
            hostId = "nsd-DESKTOP-10.227.248.99",
            displayName = "DESKTOP-IRV97TL",
            ipAddress = "10.227.248.99",
            port = 47989,
            source = DiscoverySource.NSD_MDNS,
            hostFingerprintSha256 = "unverified-until-probe",
            onlineState = HostOnlineState.PROBING
        )
        val mergedAfterNsd = coordinator.onNsdHostDiscovered(nsdNew)
        assertEquals("Orphaned placeholder must be merged cleanly into 1 row", 1, mergedAfterNsd.hosts.size)
        assertEquals("10.227.248.99", mergedAfterNsd.hosts.single().ipAddress)
        assertEquals("host-uuid-1234", mergedAfterNsd.hosts.single().uniqueId)
    }

    @Test
    fun malformedHexChallengeAndNon200XmlStatusAndApplistErrorsAreHandledSafely() {
        // Strict XML status_code validation
        val badCodeServerXml = "<root status_code=\"abc\"><uniqueid>u1</uniqueid><hostname>H</hostname></root>"
        assertNull(SunshineXmlParser.parseServerInfo(badCodeServerXml))
        val errCodeServerXml = "<root status_code=\"401\"><uniqueid>u1</uniqueid><hostname>H</hostname></root>"
        assertNull(SunshineXmlParser.parseServerInfo(errCodeServerXml))
        val errAppsXml = "<root status_code=\"503\"><App><ID>1</ID><AppTitle>X</AppTitle></App></root>"
        assertTrue(SunshineXmlParser.parseAppList(errAppsXml).isEmpty())

        // Malformed hex in challengeresponse returns NetworkError instead of uncaught IllegalArgumentException
        val file = File(tempFolder.root, "malformed_hex.vault")
        val transport = FakeSunshineHostProtocolTransport(hostPin = "1212")
        transport.overrideChallengeResponseHex = "ZZZZ_NOT_HEX"
        val coordinator = AndroidGamingCoordinator(PersistentKeystoreVault(file, newCipher()), transport, FakeMoonlightLauncher(true))
        val discovered = coordinator.addManualHostAndProbe("10.227.248.12").hosts.single()
        val pairFail = coordinator.pairHost(discovered, explicitPin4 = "1212")
        assertEquals(ClientSessionState.ERROR, pairFail.sessionState)
        assertTrue(pairFail.diagnostic.contains("Pairing failed", ignoreCase = true))

        // /applist failure surfaces warning in diagnostic
        transport.overrideChallengeResponseHex = null
        transport.failApplistWith = "HTTP 503 /applist unavailable"
        val pairedWithApplistWarn = coordinator.pairHost(discovered, explicitPin4 = "1212")
        assertEquals(ClientSessionState.READY, pairedWithApplistWarn.sessionState)
        assertTrue(pairedWithApplistWarn.apps.isEmpty())
        assertTrue(pairedWithApplistWarn.diagnostic.contains("/applist", ignoreCase = true))
    }

    @Test
    fun secretRedactionAndMalformedTruncatedXmlSafetyHoldUnderAdversarialInputs() {
        val file = File(tempFolder.root, "redaction_fuzz.vault")
        val vault = PersistentKeystoreVault(file, newCipher())
        val id = vault.getOrCreateClientIdentity()

        // toString() must never leak base64 PKCS#8 private key material into logs
        val identityLog = id.toString()
        assertFalse("Private key base64 leaked in identity.toString()", identityLog.contains(id.clientPrivateKeyPkcs8B64))
        assertTrue(identityLog.contains("REDACTED_PKCS8"))

        // Malformed / empty / BOM / truncated / missing-ID XML fuzzing
        assertNull(SunshineXmlParser.parseServerInfo(""))
        assertNull(SunshineXmlParser.parseServerInfo("\uFEFF<root><unclosed>"))
        assertNull(SunshineXmlParser.parseServerInfo("<root status_code=\"200\"><hostname>NoUniqueId</hostname></root>"))
        assertTrue(SunshineXmlParser.parseAppList("").isEmpty())
        assertTrue(SunshineXmlParser.parseAppList("<root status_code=\"200\"><App><AppTitle>MissingId</AppTitle></App></root>").isEmpty())

        // Revoked host cannot be reconnected after unpair
        val transport = FakeSunshineHostProtocolTransport(hostPin = "2468")
        val coordinator = AndroidGamingCoordinator(vault, transport, FakeMoonlightLauncher(true))
        val host = coordinator.addManualHostAndProbe("10.227.248.12").hosts.single()
        coordinator.pairHost(host, explicitPin4 = "2468")
        coordinator.unpairAndRevoke("host-uuid-1234")
        val reconnectAfterRevoke = coordinator.connectAndSyncTrustedHost("host-uuid-1234")
        assertEquals(ClientSessionState.DISCONNECTED, reconnectAfterRevoke.sessionState)
        assertTrue(reconnectAfterRevoke.diagnostic.contains("Pair first", ignoreCase = true))
    }

    @Test
    fun stopDesktopModeNeverCancelsActiveGamingStreamOrMutatesReadySession() {
        val file = File(tempFolder.root, "desktop_stop.vault")
        val transport = FakeSunshineHostProtocolTransport(hostPin = "1357")
        val launcher = FakeMoonlightLauncher(installed = true)
        val coordinator = AndroidGamingCoordinator(PersistentKeystoreVault(file, newCipher()), transport, launcher)

        val host = coordinator.addManualHostAndProbe("10.227.248.12").hosts.single()
        coordinator.pairHost(host, explicitPin4 = "1357")
        coordinator.requestMode(EngineMode.GAMING)
        transport.serverBusyGameId = 142981234
        val active = coordinator.pollHostStreamActivation("host-uuid-1234")
        assertEquals(ClientSessionState.GAMING_ACTIVE, active.sessionState)
        assertEquals(0, transport.cancelCalls.size)

        val afterDesktopStop = coordinator.stopDesktopMode()
        assertEquals("Stopping gated Desktop mode must never send Sunshine /cancel", 0, transport.cancelCalls.size)
        assertEquals(ClientSessionState.GAMING_ACTIVE, afterDesktopStop.sessionState)
        assertTrue(afterDesktopStop.diagnostic.contains("CONDITIONAL_NOT_IMPLEMENTED"))
    }

    @Test
    fun encryptedPreferencesPersistQualityDeadzoneAndPhoneHapticAcrossRestartsWithBackoffReconnect() {
        val file = File(tempFolder.root, "prefs_and_backoff.vault")
        val cipher = newCipher()
        val transport = FakeSunshineHostProtocolTransport(hostPin = "9201")
        val launcher = FakeMoonlightLauncher(installed = true)

        // First launch: configure quality, deadzone (clamped), vibration fallback, and pair host
        val vault1 = PersistentKeystoreVault(file, cipher)
        val coord1 = AndroidGamingCoordinator(vault1, transport, launcher)
        coord1.updateQuality(
            StreamQualityConfig(
                resolution = "1280x720",
                fps = 60,
                bitrateKbps = 6500,
                codec = "H264",
                audioFxOn = true
            )
        )
        coord1.setControllerDeadzone(0.18f)
        coord1.setPhoneVibrationFallback(true)

        val discovered = coord1.addManualHostAndProbe("10.227.248.12").hosts.single()
        val paired = coord1.pairHost(discovered, explicitPin4 = "9201")
        assertEquals(ClientSessionState.READY, paired.sessionState)

        // Simulated restart: fresh vault + coordinator reading the same encrypted vault file
        val vault2 = PersistentKeystoreVault(file, cipher)
        val coord2 = AndroidGamingCoordinator(vault2, transport, launcher)
        val restored = coord2.currentSnapshot()
        assertEquals("1280x720", restored.quality.resolution)
        assertEquals(6500, restored.quality.bitrateKbps)
        assertEquals("H264", restored.quality.codec)
        assertEquals(0.18f, restored.controllerDeadzone, 0.001f)
        assertTrue(restored.allowPhoneVibrationFallback)

        // Connect saved trusted host cleanly -> READY
        val synced = coord2.connectAndSyncTrustedHost("host-uuid-1234")
        assertEquals(ClientSessionState.READY, synced.sessionState)

        // Unreachable during backoff reports RECONNECTING honestly after bounded retries
        transport.simulateOffline = true
        val offlineRetry = coord2.reconnectWithBackoff("host-uuid-1234", maxAttempts = 2, baseDelayMs = 1L)
        assertEquals(ClientSessionState.RECONNECTING, offlineRetry.sessionState)
        assertTrue(offlineRetry.diagnostic.contains("2 attempt", ignoreCase = true))

        // Recovery succeeds when host comes back online
        transport.simulateOffline = false
        val recovered = coord2.reconnectWithBackoff("host-uuid-1234", maxAttempts = 2, baseDelayMs = 1L)
        assertEquals(ClientSessionState.READY, recovered.sessionState)
    }
}
