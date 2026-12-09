package dev.nexadesk.client

import dev.nexadesk.client.protocol.ClientCertificateBuilder
import dev.nexadesk.client.protocol.ControlPlaneApiClient
import dev.nexadesk.client.protocol.ControlPlaneConnectionState
import dev.nexadesk.client.protocol.ControlPlaneEndpointConfig
import dev.nexadesk.client.protocol.ControlPlaneResult
import dev.nexadesk.client.protocol.RealControlPlaneTlsTransport
import dev.nexadesk.client.protocol.SimpleJson
import dev.nexadesk.client.security.JvmAesGcmCipher
import dev.nexadesk.client.security.PairingAuthManager
import dev.nexadesk.client.security.PairingChallenge
import dev.nexadesk.client.security.PersistentKeystoreVault
import dev.nexadesk.client.session.AndroidGamingCoordinator
import dev.nexadesk.client.streaming.GamingStreamLauncher
import dev.nexadesk.client.streaming.MoonlightEngineAvailability
import dev.nexadesk.client.streaming.StreamLaunchResult
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.BufferedInputStream
import java.io.ByteArrayOutputStream
import java.net.InetAddress
import java.security.KeyStore
import java.security.MessageDigest
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import javax.net.ssl.KeyManagerFactory
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLServerSocket
import dev.nexadesk.client.protocol.SunshineHttpTransport
import dev.nexadesk.client.protocol.HttpCallResult
import dev.nexadesk.client.protocol.SunshineAppEntry
import dev.nexadesk.client.security.ClientIdentityMaterial
import dev.nexadesk.client.security.TrustedHostRecord
import java.security.cert.X509Certificate

/**
 * Genuine real-socket HTTPS/TLS integration server validating Android's `ControlPlaneApiClient`
 * and `AndroidGamingCoordinator` over loopback TLS 1.2/1.3 sockets with SHA-256 cert pinning,
 * RFC-2104 HMAC-SHA256 pairing, token rotation, permissions, revocation, timeouts, and error sanitization.
 */
internal class LocalControlPlaneTlsTestServer(
    val adminToken: String = "android-test-admin-secret-5566"
) : AutoCloseable {
    val identity = ClientCertificateBuilder.generateRsa2048SelfSigned("127.0.0.1")
    val certSha256Hex: String = MessageDigest.getInstance("SHA-256")
        .digest(identity.certificate.encoded)
        .joinToString("") { "%02x".format(it) }

    private val running = AtomicBoolean(true)
    private val serverSocket: SSLServerSocket
    private val executor = Executors.newCachedThreadPool()

    @Volatile var artificialDelayMs: Long = 0L
    @Volatile var returnMalformedJson: Boolean = false
    @Volatile var omitProtocolHeader: Boolean = false
    @Volatile var wanRemoteAccessEnabled: Boolean = false
    @Volatile var wanOverlayIp: String = "100.88.10.10"
    @Volatile var wanRouteType: String = "peer_relay"

    private val lock = Any()
    private val challenges = linkedMapOf<String, ChallengeEntry>()
    private val devices = linkedMapOf<String, MutableMap<String, Any?>>()
    private val sessions = linkedMapOf<String, MutableMap<String, Any?>>()
    private var tokenSeq = 1

    private data class ChallengeEntry(
        val challenge: PairingChallenge,
        val pin: String,
        var consumed: Boolean = false
    )

    init {
        val ks = KeyStore.getInstance(KeyStore.getDefaultType()).apply {
            load(null, null)
            setKeyEntry("server", identity.keyPair.private, charArrayOf(), arrayOf(identity.certificate))
        }
        val kmf = KeyManagerFactory.getInstance(KeyManagerFactory.getDefaultAlgorithm()).apply {
            init(ks, charArrayOf())
        }
        val sslCtx = SSLContext.getInstance("TLS").apply {
            init(kmf.keyManagers, null, null)
        }
        serverSocket = (sslCtx.serverSocketFactory.createServerSocket(
            0,
            16,
            InetAddress.getByName("127.0.0.1")
        ) as SSLServerSocket)

        executor.execute {
            while (running.get()) {
                val sock = try {
                    serverSocket.accept()
                } catch (_: Exception) {
                    break
                }
                executor.execute {
                    sock.use { s -> handleSocket(s) }
                }
            }
        }
    }

    val port: Int get() = serverSocket.localPort

    fun issueChallenge(
        challengeId: String,
        pin: String,
        expiresAtSecs: Long = (System.currentTimeMillis() / 1000L) + 180L
    ): String {
        val nonce = "0123456789abcdef0123456789abcdef"
        synchronized(lock) {
            challenges[challengeId] = ChallengeEntry(
                challenge = PairingChallenge(
                    challengeId = challengeId,
                    hostId = "win-host-test",
                    hostFingerprintSha256 = certSha256Hex,
                    nonceHex = nonce,
                    issuedAtEpochSecs = expiresAtSecs - 180L,
                    expiresAtEpochSecs = expiresAtSecs
                ),
                pin = pin
            )
        }
        return "nexadesk-pair://v1?host_id=win-host-test&host_name=TestPC&ip=127.0.0.1&fp=$certSha256Hex&challenge_id=$challengeId&nonce=$nonce&exp=$expiresAtSecs"
    }

    private fun handleSocket(sock: java.net.Socket) {
        val input = BufferedInputStream(sock.getInputStream())
        val lineBuf = ByteArrayOutputStream()
        fun readLineAscii(): String? {
            lineBuf.reset()
            while (true) {
                val b = input.read()
                if (b == -1) return if (lineBuf.size() == 0) null else lineBuf.toString(Charsets.UTF_8.name())
                if (b == '\n'.code) break
                if (b != '\r'.code) lineBuf.write(b)
            }
            return lineBuf.toString(Charsets.UTF_8.name())
        }

        val reqLine = readLineAscii() ?: return
        val parts = reqLine.split(' ')
        if (parts.size < 2) return
        val method = parts[0]
        val path = parts[1]

        val headers = linkedMapOf<String, String>()
        while (true) {
            val h = readLineAscii() ?: break
            if (h.isEmpty()) break
            val idx = h.indexOf(':')
            if (idx > 0) {
                headers[h.substring(0, idx).trim().lowercase()] = h.substring(idx + 1).trim()
            }
        }
        val contentLen = headers["content-length"]?.toIntOrNull() ?: 0
        val bodyBytes = ByteArray(contentLen)
        var readTotal = 0
        while (readTotal < contentLen) {
            val n = input.read(bodyBytes, readTotal, contentLen - readTotal)
            if (n <= 0) break
            readTotal += n
        }
        val reqBody = String(bodyBytes, 0, readTotal, Charsets.UTF_8)

        if (artificialDelayMs > 0L) {
            Thread.sleep(artificialDelayMs)
        }

        val (status, respJson) = route(method, path, headers, reqBody)
        val bodyOut = if (returnMalformedJson) "{broken-json" else respJson
        val raw = buildString {
            append("HTTP/1.1 $status OK\r\n")
            append("Content-Type: application/json\r\n")
            if (!omitProtocolHeader) {
                append("x-nexadesk-protocol: 1.0\r\n")
            }
            append("Content-Length: ${bodyOut.toByteArray(Charsets.UTF_8).size}\r\n")
            append("Connection: close\r\n\r\n")
            append(bodyOut)
        }
        sock.getOutputStream().write(raw.toByteArray(Charsets.UTF_8))
        sock.getOutputStream().flush()
    }

    private fun route(
        method: String,
        path: String,
        headers: Map<String, String>,
        reqBody: String
    ): Pair<Int, String> {
        val bearer = headers["authorization"]?.removePrefix("Bearer ")?.trim()

        if (method == "GET" && path == "/healthz") {
            return 200 to SimpleJson.stringifyObject(
                mapOf(
                    "ok" to true,
                    "status" to "healthy",
                    "protocol_version" to "1.0",
                    "host_id" to "win-host-test",
                    "streaming_proxy_enabled" to false
                )
            )
        }
        if (method == "GET" && path == "/api/v1/capabilities") {
            return 200 to SimpleJson.stringifyObject(
                mapOf(
                    "ok" to true,
                    "protocol_version" to "1.0",
                    "host_id" to "win-host-test",
                    "tls_configured" to true,
                    "clipboard_opt_in_enabled" to true,
                    "streaming_engine_control_only" to true,
                    "public_wan_relay_active" to false
                )
            )
        }
        if (method == "POST" && path == "/api/v1/pairing/confirm") {
            val req = SimpleJson.parseObject(reqBody) ?: return 400 to """{"message":"Bad JSON"}"""
            val cid = req["challenge_id"] as? String ?: return 400 to """{"message":"Missing challenge"}"""
            val devId = req["device_id"] as? String ?: return 400 to """{"message":"Missing device_id"}"""
            val devName = req["device_name"] as? String ?: devId
            val devType = req["device_type"] as? String ?: "android"
            val fp = req["host_fingerprint_sha256"] as? String ?: ""
            val proof = req["proof_hmac_hex"] as? String ?: ""

            synchronized(lock) {
                val entry = challenges[cid] ?: return 404 to """{"message":"Unknown pairing challenge"}"""
                if (entry.consumed) return 409 to """{"message":"Challenge already consumed"}"""
                val now = System.currentTimeMillis() / 1000L
                if (now > entry.challenge.expiresAtEpochSecs) return 410 to """{"message":"Pairing challenge expired"}"""
                if (!fp.equals(certSha256Hex, ignoreCase = true)) {
                    return 401 to """{"message":"Host fingerprint mismatch"}"""
                }
                val expectedProof = PairingAuthManager.computeProof(entry.pin, entry.challenge, devId)
                if (!proof.equals(expectedProof, ignoreCase = true)) {
                    return 401 to """{"message":"Invalid pairing PIN proof"}"""
                }
                entry.consumed = true
                val perms = mutableMapOf<String, Any?>(
                    "view" to true,
                    "input" to true,
                    "audio" to true,
                    "files" to false,
                    "clipboard" to false,
                    "gamepad" to true,
                    "system_actions" to false
                )
                val dev = mutableMapOf<String, Any?>(
                    "device_id" to devId,
                    "device_name" to devName,
                    "device_type" to devType,
                    "host_id" to "win-host-test",
                    "revoked" to false,
                    "permissions" to perms,
                    "allowed_folders" to emptyList<String>()
                )
                devices[devId] = dev
                val tok = "sess-tok-${tokenSeq++}"
                val sessId = "sess-$tokenSeq"
                val sess = mutableMapOf<String, Any?>(
                    "session_id" to sessId,
                    "device_id" to devId,
                    "engine_mode" to (req["engine_mode"] as? String ?: "gaming"),
                    "protocol_version" to "1.0",
                    "created_at_secs" to now,
                    "last_activity_secs" to now,
                    "expires_at_secs" to now + 3600L,
                    "state" to "active",
                    "_token" to tok
                )
                sessions[sessId] = sess
                return 201 to SimpleJson.stringifyObject(
                    mapOf(
                        "ok" to true,
                        "device" to dev,
                        "session" to sess,
                        "session_token" to tok,
                        "streaming_engine_proxied" to false
                    )
                )
            }
        }
        if (method == "GET" && path == "/api/v1/sessions/current") {
            synchronized(lock) {
                val sess = sessions.values.firstOrNull { it["_token"] == bearer && it["state"] == "active" }
                    ?: return 401 to """{"message":"Invalid or expired session bearer"}"""
                val dev = devices[sess["device_id"]] ?: return 401 to """{"message":"Unknown device"}"""
                if (dev["revoked"] == true) return 403 to """{"message":"Device has been revoked"}"""
                return 200 to SimpleJson.stringifyObject(mapOf("ok" to true, "device" to dev, "session" to sess))
            }
        }
        if (method == "POST" && path == "/api/v1/clipboard/authorize") {
            synchronized(lock) {
                val sess = sessions.values.firstOrNull { it["_token"] == bearer && it["state"] == "active" }
                    ?: return 401 to """{"message":"Unauthorized session"}"""
                val dev = devices[sess["device_id"]]!!
                @Suppress("UNCHECKED_CAST")
                val perms = dev["permissions"] as Map<String, Any?>
                if (perms["clipboard"] != true) {
                    return 403 to """{"message":"Clipboard permission denied for device"}"""
                }
                return 200 to """{"ok":true}"""
            }
        }
        if (method == "POST" && path.startsWith("/api/v1/sessions/") && path.endsWith("/disconnect")) {
            val sid = path.removePrefix("/api/v1/sessions/").removeSuffix("/disconnect")
            synchronized(lock) {
                val sess = sessions[sid]
                if (sess == null || sess["_token"] != bearer) {
                    return 401 to """{"message":"Unauthorized disconnect"}"""
                }
                sess["state"] = "disconnected"
                return 200 to """{"ok":true,"state":"disconnected"}"""
            }
        }
        if (method == "POST" && path.startsWith("/api/v1/sessions/") && path.endsWith("/reconnect")) {
            if (bearer != adminToken) return 401 to """{"message":"Admin bearer required"}"""
            val sid = path.removePrefix("/api/v1/sessions/").removeSuffix("/reconnect")
            val req = SimpleJson.parseObject(reqBody) ?: emptyMap()
            val did = req["device_id"] as? String ?: ""
            synchronized(lock) {
                val sess = sessions[sid] ?: return 404 to """{"message":"Session not found"}"""
                val dev = devices[did] ?: return 404 to """{"message":"Device not found"}"""
                if (dev["revoked"] == true) return 403 to """{"message":"Revoked device cannot reconnect"}"""
                val newTok = "sess-tok-${tokenSeq++}"
                sess["_token"] = newTok
                sess["state"] = "active"
                return 200 to SimpleJson.stringifyObject(
                    mapOf("ok" to true, "session" to sess, "session_token" to newTok)
                )
            }
        }
        if (method == "POST" && path.startsWith("/api/v1/devices/") && path.endsWith("/revoke")) {
            if (bearer != adminToken) return 401 to """{"message":"Admin bearer required"}"""
            val did = path.removePrefix("/api/v1/devices/").removeSuffix("/revoke")
            synchronized(lock) {
                val dev = devices[did] ?: return 404 to """{"message":"Device not found"}"""
                dev["revoked"] = true
                sessions.values.filter { it["device_id"] == did }.forEach { it["state"] = "revoked" }
                return 200 to SimpleJson.stringifyObject(mapOf("ok" to true, "revoked" to true, "device_id" to did))
            }
        }
        if (method == "GET" && path == "/api/v1/wan/status") {
            synchronized(lock) {
                val sess = sessions.values.firstOrNull { it["_token"] == bearer && it["state"] == "active" }
                    ?: return 401 to """{"message":"Unauthorized WAN status check"}"""
                val dev = devices[sess["device_id"]]!!
                if (dev["revoked"] == true) return 403 to """{"message":"Device revoked"}"""
                return 200 to SimpleJson.stringifyObject(
                    mapOf(
                        "ok" to true,
                        "overlay_ip" to wanOverlayIp,
                        "route_type" to wanRouteType,
                        "policy" to mapOf(
                            "remote_access_enabled" to wanRemoteAccessEnabled,
                            "require_overlay_ip_only" to true
                        )
                    )
                )
            }
        }
        if (method == "POST" && path == "/api/v1/wan/authorize-session") {
            val req = SimpleJson.parseObject(reqBody) ?: emptyMap()
            val reqIp = (req["overlay_ip"] as? String).orEmpty().trim()
            val peerKey = (req["peer_public_key"] as? String)?.trim()
            synchronized(lock) {
                val sess = sessions.values.firstOrNull { it["_token"] == bearer && it["state"] == "active" }
                    ?: return 401 to """{"message":"Unauthorized session"}"""
                val dev = devices[sess["device_id"]]!!
                if (dev["revoked"] == true) return 403 to """{"message":"Revoked device cannot start WAN session"}"""
                if (!wanRemoteAccessEnabled) {
                    return 403 to """{"message":"Remote Internet access is disabled by default on host"}"""
                }
                if (peerKey != null && peerKey.length < 16) {
                    return 400 to """{"message":"Invalid peer_public_key format"}"""
                }
                val isOverlayV4 = reqIp.split(".").let { parts ->
                    parts.size == 4 && parts[0].toIntOrNull() == 100 && (parts[1].toIntOrNull() in 64..127)
                }
                val isOverlayV6 = reqIp.contains(":") && reqIp.lowercase().startsWith("fd") && reqIp != "::1"
                if (!isOverlayV4 && !isOverlayV6) {
                    return 400 to """{"message":"Raw public/LAN IP rejected; requires 100.64.0.0/10 or fd00::/8 overlay address"}"""
                }
                return 200 to SimpleJson.stringifyObject(
                    mapOf(
                        "ok" to true,
                        "authorized" to true,
                        "overlay_ip" to reqIp,
                        "peer_identity_verified" to (peerKey != null),
                        "route_type" to wanRouteType,
                        "target_app" to "Desktop",
                        "gb_per_hour_estimate" to 2.25
                    )
                )
            }
        }
        if (method == "POST" && path == "/api/v1/wan/disconnect") {
            synchronized(lock) {
                val sess = sessions.values.firstOrNull { it["_token"] == bearer && it["state"] == "active" }
                    ?: return 401 to """{"message":"Unauthorized WAN disconnect"}"""
                sess["wan_disconnected"] = true
                return 200 to """{"ok":true,"disconnected":true}"""
            }
        }
        return 404 to """{"message":"Not found"}"""
    }

    override fun close() {
        running.set(false)
        runCatching { serverSocket.close() }
        executor.shutdownNow()
    }
}

class ControlPlaneIntegrationTest {
    @Rule
    @JvmField
    val tempFolder = TemporaryFolder()

    private fun newCoordinator(): AndroidGamingCoordinator {
        val vault = PersistentKeystoreVault(tempFolder.newFile("cp_vault.dat"), JvmAesGcmCipher(ByteArray(32) { 7 }))
        val dummyTransport = object : SunshineHttpTransport {
            override fun httpGet(ip: String, port: Int, pathAndQuery: String, readTimeoutMs: Int) =
                HttpCallResult.Failure("unused")
            override fun httpsGet(
                ip: String,
                httpsPort: Int,
                pathAndQuery: String,
                identity: ClientIdentityMaterial,
                pinnedServerCert: X509Certificate,
                readTimeoutMs: Int
            ) = HttpCallResult.Failure("unused")
        }
        val dummyLauncher = object : GamingStreamLauncher {
            override fun probeEngine() = MoonlightEngineAvailability(false, null, null, false)
            override fun launchGameStream(host: TrustedHostRecord, app: SunshineAppEntry) =
                StreamLaunchResult.EngineMissing("unused")
        }
        return AndroidGamingCoordinator(vault, dummyTransport, dummyLauncher)
    }

    @Test
    fun controlPlaneEndToEndRealTlsSocket_coversAllSuccessAndFailureScenarios() {
        LocalControlPlaneTlsTestServer().use { server ->
            val client = ControlPlaneApiClient()
            val goodCfg = ControlPlaneEndpointConfig(
                hostIp = "127.0.0.1",
                port = server.port,
                expectedCertSha256Hex = server.certSha256Hex,
                timeoutMs = 2_000,
                allowLoopbackForTests = true
            )

            // 1. Invalid certificate fingerprint rejection
            val badPinCfg = goodCfg.copy(expectedCertSha256Hex = "a".repeat(64))
            val pinErr = client.healthz(badPinCfg) as ControlPlaneResult.Failure
            assertTrue(pinErr.isCertPinError)
            assertEquals("certificate_pin_error", pinErr.code)
            assertEquals(ControlPlaneConnectionState.FAILED, client.connectionState)

            // 2. Healthy pinned TLS /healthz & /capabilities
            val healthOk = client.healthz(goodCfg) as ControlPlaneResult.Success
            assertTrue(healthOk.value.ok)
            assertFalse(healthOk.value.streamingProxyEnabled)
            val capsOk = client.capabilities(goodCfg) as ControlPlaneResult.Success
            assertTrue(capsOk.value.streamingEngineControlOnly)
            assertFalse(capsOk.value.publicWanRelayActive)
            assertEquals(ControlPlaneConnectionState.CONNECTED, client.connectionState)

            // 3. Expired pairing rejection
            val expiredUri = server.issueChallenge("chg-exp", "654321", expiresAtSecs = 100L)
            val expiredQr = ControlPlaneApiClient.parseQrPairingUri(expiredUri)!!
            val expRes = client.confirmPairing(goodCfg, expiredQr, "654321", "moto-g34-1", "Moto G34") as ControlPlaneResult.Failure
            assertEquals("expired", expRes.code)

            // 4. Invalid PIN pairing rejection (PIN must NEVER appear in message)
            val validPin = "482913"
            val wrongPin = "111222"
            val activeUri = server.issueChallenge("chg-live", validPin)
            val activeQr = ControlPlaneApiClient.parseQrPairingUri(activeUri)!!
            val badPinRes = client.confirmPairing(goodCfg, activeQr, wrongPin, "moto-g34-1", "Moto G34") as ControlPlaneResult.Failure
            assertTrue(badPinRes.isAuthError)
            assertEquals("unauthorized", badPinRes.code)
            assertFalse(badPinRes.message.contains(wrongPin))

            // 5. Valid pairing, device registration, and active session retrieval
            val paired = (client.confirmPairing(goodCfg, activeQr, validPin, "moto-g34-1", "Moto G34")
                as ControlPlaneResult.Success).value
            assertEquals("moto-g34-1", paired.device.deviceId)
            assertFalse(paired.streamingEngineProxied)

            val curr = (client.getCurrentSession(goodCfg, paired.sessionToken) as ControlPlaneResult.Success).value
            assertEquals(paired.session.sessionId, curr.session.sessionId)

            // 6. Permission denial when clipboard permission is false
            val permDenied = client.authorizeClipboard(goodCfg, paired.sessionToken, "secret clip") as ControlPlaneResult.Failure
            assertEquals("forbidden", permDenied.code)
            assertTrue(permDenied.isAuthError)

            // 7. Reconnect token rotation & unauthorized check on old token
            val wrongAdmin = "wrong-admin-999"
            val unauthReconnect = client.reconnectSession(goodCfg, wrongAdmin, paired.session.sessionId, "moto-g34-1")
                as ControlPlaneResult.Failure
            assertEquals("unauthorized", unauthReconnect.code)
            assertFalse(unauthReconnect.message.contains(wrongAdmin))

            val (reconnectedSess, rotatedToken) = (client.reconnectSession(
                goodCfg,
                server.adminToken,
                paired.session.sessionId,
                "moto-g34-1"
            ) as ControlPlaneResult.Success).value
            assertEquals("active", reconnectedSess.state)
            assertNotEquals(paired.sessionToken, rotatedToken)
            assertTrue(client.getCurrentSession(goodCfg, paired.sessionToken) is ControlPlaneResult.Failure)
            assertTrue(client.getCurrentSession(goodCfg, rotatedToken) is ControlPlaneResult.Success)

            // 8. Request timeout handling
            server.artificialDelayMs = 800L
            val timeoutCfg = goodCfg.copy(timeoutMs = 250)
            val toRes = client.healthz(timeoutCfg) as ControlPlaneResult.Failure
            assertTrue(toRes.isTimeout)
            assertEquals("timeout", toRes.code)
            server.artificialDelayMs = 0L

            // 9. Malformed response handling
            server.returnMalformedJson = true
            val malRes = client.healthz(goodCfg) as ControlPlaneResult.Failure
            assertEquals("malformed_response", malRes.code)
            server.returnMalformedJson = false

            // 10. Revocation locks out subsequent session access
            val revoked = client.revokeDevice(goodCfg, server.adminToken, "moto-g34-1") as ControlPlaneResult.Success
            assertTrue(revoked.value)
            val afterRevoke = client.getCurrentSession(goodCfg, rotatedToken) as ControlPlaneResult.Failure
            assertTrue(afterRevoke.isAuthError)

            // 11. Coordinator QR integration + disconnect + offline recovery check
            val coord = newCoordinator()
            val uri2 = server.issueChallenge("chg-coord", "909090")
            val snapPaired = coord.pairWithControlPlaneQr(
                pairingUri = uri2,
                pairingPin = "909090",
                port = server.port,
                allowLoopbackForTests = true
            )
            assertEquals(ControlPlaneConnectionState.CONNECTED, snapPaired.controlPlaneState)
            assertTrue(snapPaired.controlPlaneHasToken)
            assertNotNull(snapPaired.controlPlaneSessionId)

            val snapVerified = coord.refreshControlPlaneSession()
            assertEquals(ControlPlaneConnectionState.CONNECTED, snapVerified.controlPlaneState)

            val snapDisc = coord.disconnectControlPlaneSession()
            assertEquals(ControlPlaneConnectionState.DISCONNECTED, snapDisc.controlPlaneState)
            assertFalse(snapDisc.controlPlaneHasToken)
        }
    }

    @Test
    fun offlineServerFailsCleanlyAndRecoversWhenOnline() {
        val server = LocalControlPlaneTlsTestServer()
        val closedPort = server.port
        val fp = server.certSha256Hex
        server.close()

        val client = ControlPlaneApiClient()
        val offlineCfg = ControlPlaneEndpointConfig(
            hostIp = "127.0.0.1",
            port = closedPort,
            expectedCertSha256Hex = fp,
            timeoutMs = 1_500,
            allowLoopbackForTests = true
        )
        val offlineRes = client.healthz(offlineCfg) as ControlPlaneResult.Failure
        assertEquals("network_error", offlineRes.code)
        assertEquals(ControlPlaneConnectionState.FAILED, client.connectionState)

        // Start live server and verify clean recovery to CONNECTED
        LocalControlPlaneTlsTestServer().use { recoveredServer ->
            val liveCfg = offlineCfg.copy(
                port = recoveredServer.port,
                expectedCertSha256Hex = recoveredServer.certSha256Hex
            )
            val ok = client.healthz(liveCfg) as ControlPlaneResult.Success
            assertTrue(ok.value.ok)
            assertEquals(ControlPlaneConnectionState.CONNECTED, client.connectionState)
        }
    }
}
