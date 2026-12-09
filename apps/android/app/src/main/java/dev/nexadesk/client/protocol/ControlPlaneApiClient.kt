package dev.nexadesk.client.protocol

import dev.nexadesk.client.discovery.HostAddressValidation
import dev.nexadesk.client.discovery.HostAddressValidator
import dev.nexadesk.client.security.PairingAuthManager
import dev.nexadesk.client.security.PairingChallenge
import java.io.IOException
import java.net.Proxy
import java.net.SocketTimeoutException
import java.net.URL
import java.net.URLDecoder
import java.security.MessageDigest
import java.security.SecureRandom
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import javax.net.ssl.HostnameVerifier
import javax.net.ssl.HttpsURLConnection
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLPeerUnverifiedException
import javax.net.ssl.TrustManager
import javax.net.ssl.X509TrustManager

enum class ControlPlaneConnectionState {
    DISCONNECTED,
    CONNECTING,
    CONNECTED,
    RECONNECTING,
    FAILED
}

data class ControlPlaneEndpointConfig(
    val hostIp: String,
    val port: Int = DEFAULT_CONTROL_PLANE_PORT,
    val expectedCertSha256Hex: String,
    val timeoutMs: Int = 5_000,
    val allowLoopbackForTests: Boolean = false
) {
    companion object {
        const val DEFAULT_CONTROL_PLANE_PORT = 47995
        const val PROTOCOL_VERSION = "1.0"
    }
}

data class ControlPlaneQrUri(
    val hostId: String,
    val hostName: String,
    val lanIp: String,
    val hostFingerprintSha256: String,
    val challengeId: String,
    val nonceHex: String,
    val expiresAtSecs: Long
)

data class ControlPlaneHealthInfo(
    val ok: Boolean,
    val status: String,
    val protocolVersion: String,
    val hostId: String,
    val streamingProxyEnabled: Boolean
)

data class ControlPlaneCapabilitiesInfo(
    val ok: Boolean,
    val protocolVersion: String,
    val hostId: String,
    val tlsConfigured: Boolean,
    val clipboardOptInEnabled: Boolean,
    val streamingEngineControlOnly: Boolean,
    val publicWanRelayActive: Boolean
)

data class ControlPlaneDevicePermissions(
    val view: Boolean = true,
    val input: Boolean = true,
    val audio: Boolean = true,
    val files: Boolean = false,
    val clipboard: Boolean = false,
    val gamepad: Boolean = false,
    val systemActions: Boolean = false
)

data class ControlPlaneDeviceInfo(
    val deviceId: String,
    val deviceName: String,
    val deviceType: String,
    val hostId: String,
    val revoked: Boolean,
    val permissions: ControlPlaneDevicePermissions,
    val allowedFolders: List<String> = emptyList()
)

data class ControlPlaneSessionInfo(
    val sessionId: String,
    val deviceId: String,
    val engineMode: String,
    val protocolVersion: String,
    val createdAtSecs: Long,
    val lastActivitySecs: Long,
    val expiresAtSecs: Long,
    val state: String
)

data class ControlPlanePairedOutcome(
    val device: ControlPlaneDeviceInfo,
    val session: ControlPlaneSessionInfo,
    val sessionToken: String,
    val streamingEngineProxied: Boolean
)

data class ControlPlaneCurrentSession(
    val device: ControlPlaneDeviceInfo,
    val session: ControlPlaneSessionInfo
)

sealed class ControlPlaneResult<out T> {
    data class Success<T>(val value: T) : ControlPlaneResult<T>()
    data class Failure(
        val code: String,
        val message: String,
        val httpStatus: Int? = null,
        val isCertPinError: Boolean = false,
        val isAuthError: Boolean = false,
        val isTimeout: Boolean = false
    ) : ControlPlaneResult<Nothing>()
}

data class ControlPlaneHttpResponse(
    val statusCode: Int,
    val protocolHeader: String?,
    val body: String
)

interface ControlPlaneTlsTransport {
    fun request(
        config: ControlPlaneEndpointConfig,
        method: String,
        path: String,
        bearerToken: String?,
        jsonBody: String?
    ): Result<ControlPlaneHttpResponse>
}

/**
 * Pure Kotlin RFC-8259 JSON parser/writer with zero external dependencies so JVM unit tests
 * and Android runtime share identical serialization behavior without Android stub mocks.
 */
object SimpleJson {
    fun parseObject(text: String): Map<String, Any?>? {
        val parsed = runCatching { Parser(text).parseRoot() }.getOrNull() ?: return null
        @Suppress("UNCHECKED_CAST")
        return parsed as? Map<String, Any?>
    }

    fun stringifyObject(map: Map<String, Any?>): String {
        val sb = StringBuilder()
        writeValue(map, sb)
        return sb.toString()
    }

    private fun writeValue(v: Any?, sb: StringBuilder) {
        when (v) {
            null -> sb.append("null")
            is Boolean -> sb.append(if (v) "true" else "false")
            is Number -> sb.append(v.toString())
            is String -> writeString(v, sb)
            is Map<*, *> -> {
                sb.append('{')
                var first = true
                for ((k, value) in v) {
                    if (!first) sb.append(',')
                    first = false
                    writeString(k.toString(), sb)
                    sb.append(':')
                    writeValue(value, sb)
                }
                sb.append('}')
            }
            is Iterable<*> -> {
                sb.append('[')
                var first = true
                for (item in v) {
                    if (!first) sb.append(',')
                    first = false
                    writeValue(item, sb)
                }
                sb.append(']')
            }
            else -> writeString(v.toString(), sb)
        }
    }

    private fun writeString(s: String, sb: StringBuilder) {
        sb.append('"')
        for (ch in s) {
            when (ch) {
                '"' -> sb.append("\\\"")
                '\\' -> sb.append("\\\\")
                '\b' -> sb.append("\\b")
                '\u000C' -> sb.append("\\f")
                '\n' -> sb.append("\\n")
                '\r' -> sb.append("\\r")
                '\t' -> sb.append("\\t")
                else -> if (ch.code < 0x20) {
                    sb.append("\\u%04x".format(ch.code))
                } else {
                    sb.append(ch)
                }
            }
        }
        sb.append('"')
    }

    private class Parser(private val src: String) {
        private var pos = 0

        fun parseRoot(): Any? {
            skipWs()
            val v = parseValue()
            skipWs()
            if (pos != src.length) error("Trailing characters at $pos")
            return v
        }

        private fun parseValue(): Any? {
            skipWs()
            if (pos >= src.length) error("Unexpected EOF")
            return when (src[pos]) {
                '{' -> parseObject()
                '[' -> parseArray()
                '"' -> parseString()
                't' -> expectLiteral("true", true)
                'f' -> expectLiteral("false", false)
                'n' -> expectLiteral("null", null)
                '-', in '0'..'9' -> parseNumber()
                else -> error("Unexpected char '${src[pos]}'")
            }
        }

        private fun expectLiteral(lit: String, value: Any?): Any? {
            if (!src.startsWith(lit, pos)) error("Expected $lit")
            pos += lit.length
            return value
        }

        private fun parseObject(): Map<String, Any?> {
            pos++ // '{'
            val map = linkedMapOf<String, Any?>()
            skipWs()
            if (pos < src.length && src[pos] == '}') {
                pos++
                return map
            }
            while (true) {
                skipWs()
                val key = parseString()
                skipWs()
                if (pos >= src.length || src[pos] != ':') error("Expected ':'")
                pos++
                val value = parseValue()
                map[key] = value
                skipWs()
                if (pos >= src.length) error("Unterminated object")
                when (src[pos]) {
                    ',' -> pos++
                    '}' -> {
                        pos++
                        return map
                    }
                    else -> error("Expected ',' or '}'")
                }
            }
        }

        private fun parseArray(): List<Any?> {
            pos++ // '['
            val list = mutableListOf<Any?>()
            skipWs()
            if (pos < src.length && src[pos] == ']') {
                pos++
                return list
            }
            while (true) {
                list.add(parseValue())
                skipWs()
                if (pos >= src.length) error("Unterminated array")
                when (src[pos]) {
                    ',' -> pos++
                    ']' -> {
                        pos++
                        return list
                    }
                    else -> error("Expected ',' or ']'")
                }
            }
        }

        private fun parseString(): String {
            if (pos >= src.length || src[pos] != '"') error("Expected '\"'")
            pos++
            val sb = StringBuilder()
            while (pos < src.length) {
                val ch = src[pos++]
                when (ch) {
                    '"' -> return sb.toString()
                    '\\' -> {
                        if (pos >= src.length) error("Unterminated escape")
                        val esc = src[pos++]
                        when (esc) {
                            '"' -> sb.append('"')
                            '\\' -> sb.append('\\')
                            '/' -> sb.append('/')
                            'b' -> sb.append('\b')
                            'f' -> sb.append('\u000C')
                            'n' -> sb.append('\n')
                            'r' -> sb.append('\r')
                            't' -> sb.append('\t')
                            'u' -> {
                                if (pos + 4 > src.length) error("Bad unicode escape")
                                sb.append(src.substring(pos, pos + 4).toInt(16).toChar())
                                pos += 4
                            }
                            else -> error("Invalid escape \\$esc")
                        }
                    }
                    else -> sb.append(ch)
                }
            }
            error("Unterminated string")
        }

        private fun parseNumber(): Number {
            val start = pos
            if (src[pos] == '-') pos++
            while (pos < src.length && src[pos].isDigit()) pos++
            var isDouble = false
            if (pos < src.length && src[pos] == '.') {
                isDouble = true
                pos++
                while (pos < src.length && src[pos].isDigit()) pos++
            }
            if (pos < src.length && (src[pos] == 'e' || src[pos] == 'E')) {
                isDouble = true
                pos++
                if (pos < src.length && (src[pos] == '+' || src[pos] == '-')) pos++
                while (pos < src.length && src[pos].isDigit()) pos++
            }
            val raw = src.substring(start, pos)
            return if (isDouble) raw.toDouble() else raw.toLong()
        }

        private fun skipWs() {
            while (pos < src.length && src[pos].isWhitespace()) pos++
        }
    }
}

class CertPinMismatchException(message: String) : CertificateException(message)

/**
 * Production Android HTTPS transport for the Phase 6/7 Control Plane:
 * enforces private LAN / approved VPN IP validation, SHA-256 leaf X.509 pinning,
 * `Proxy.NO_PROXY`, bounded connect/read timeouts, and `x-nexadesk-protocol` checks.
 */
class RealControlPlaneTlsTransport : ControlPlaneTlsTransport {
    override fun request(
        config: ControlPlaneEndpointConfig,
        method: String,
        path: String,
        bearerToken: String?,
        jsonBody: String?
    ): Result<ControlPlaneHttpResponse> {
        val hostValidation = if (config.allowLoopbackForTests && config.hostIp == "127.0.0.1") {
            HostAddressValidation.Valid("127.0.0.1", false)
        } else {
            HostAddressValidator.validate(config.hostIp)
        }
        val normalizedIp = when (hostValidation) {
            is HostAddressValidation.Valid -> hostValidation.normalizedIp
            is HostAddressValidation.Invalid -> {
                return Result.failure(IllegalArgumentException(hostValidation.reason))
            }
        }
        val expectedFp = config.expectedCertSha256Hex.trim().lowercase()
        if (!Regex("^[0-9a-f]{64}$").matches(expectedFp)) {
            return Result.failure(IllegalArgumentException("Certificate SHA-256 pin must be 64 hex characters."))
        }

        var conn: HttpsURLConnection? = null
        return try {
            val sslContext = buildPinnedSha256SslContext(expectedFp)
            val url = URL("https", normalizedIp, config.port, path)
            conn = (url.openConnection(Proxy.NO_PROXY) as HttpsURLConnection).apply {
                sslSocketFactory = sslContext.socketFactory
                hostnameVerifier = HostnameVerifier { _, session ->
                    try {
                        val leaf = session.peerCertificates.firstOrNull() as? X509Certificate ?: return@HostnameVerifier false
                        verifyLeafSha256(leaf, expectedFp)
                    } catch (_: SSLPeerUnverifiedException) {
                        false
                    }
                }
                val effectiveTimeout = config.timeoutMs.coerceIn(200, 30_000)
                connectTimeout = effectiveTimeout
                readTimeout = effectiveTimeout
                requestMethod = method
                useCaches = false
                setRequestProperty("x-nexadesk-protocol", ControlPlaneEndpointConfig.PROTOCOL_VERSION)
                if (!bearerToken.isNullOrBlank()) {
                    setRequestProperty("authorization", "Bearer ${bearerToken.trim()}")
                }
                if (jsonBody != null) {
                    doOutput = true
                    setRequestProperty("content-type", "application/json")
                    outputStream.use { out ->
                        out.write(jsonBody.toByteArray(Charsets.UTF_8))
                        out.flush()
                    }
                }
            }

            val status = conn.responseCode
            val proto = conn.getHeaderField("x-nexadesk-protocol")
            val stream = if (status in 200..299) conn.inputStream else conn.errorStream
            val body = stream?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }.orEmpty()
            Result.success(
                ControlPlaneHttpResponse(
                    statusCode = status,
                    protocolHeader = proto,
                    body = body
                )
            )
        } catch (e: Exception) {
            Result.failure(e)
        } finally {
            conn?.disconnect()
        }
    }

    companion object {
        private fun sha256HexBytes(bytes: ByteArray): String =
            MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }

        fun verifyLeafSha256(cert: X509Certificate, expectedSha256Hex: String): Boolean {
            val actual = sha256HexBytes(cert.encoded).lowercase()
            return MessageDigest.isEqual(
                actual.toByteArray(Charsets.UTF_8),
                expectedSha256Hex.trim().lowercase().toByteArray(Charsets.UTF_8)
            )
        }

        private fun buildPinnedSha256SslContext(expectedSha256Hex: String): SSLContext {
            val trustManager = object : X509TrustManager {
                override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) = Unit
                override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
                    val leaf = chain?.firstOrNull()
                        ?: throw CertPinMismatchException("Server presented an empty TLS certificate chain.")
                    if (!verifyLeafSha256(leaf, expectedSha256Hex)) {
                        throw CertPinMismatchException("TLS certificate SHA-256 fingerprint mismatch.")
                    }
                }

                override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
            }
            return SSLContext.getInstance("TLS").apply {
                init(null, arrayOf<TrustManager>(trustManager), SecureRandom())
            }
        }
    }
}

class ControlPlaneApiClient(
    private val transport: ControlPlaneTlsTransport = RealControlPlaneTlsTransport()
) {
    @Volatile
    var connectionState: ControlPlaneConnectionState = ControlPlaneConnectionState.DISCONNECTED
        private set

    fun healthz(config: ControlPlaneEndpointConfig): ControlPlaneResult<ControlPlaneHealthInfo> {
        return when (val r = callJson(config, "GET", "/healthz", null, null)) {
            is ControlPlaneResult.Failure -> r
            is ControlPlaneResult.Success -> {
                val m = r.value
                ControlPlaneResult.Success(
                    ControlPlaneHealthInfo(
                        ok = m["ok"] as? Boolean ?: false,
                        status = m["status"] as? String ?: "unknown",
                        protocolVersion = m["protocol_version"] as? String ?: "",
                        hostId = m["host_id"] as? String ?: "",
                        streamingProxyEnabled = m["streaming_proxy_enabled"] as? Boolean ?: false
                    )
                )
            }
        }
    }

    fun capabilities(config: ControlPlaneEndpointConfig): ControlPlaneResult<ControlPlaneCapabilitiesInfo> {
        return when (val r = callJson(config, "GET", "/api/v1/capabilities", null, null)) {
            is ControlPlaneResult.Failure -> r
            is ControlPlaneResult.Success -> {
                val m = r.value
                ControlPlaneResult.Success(
                    ControlPlaneCapabilitiesInfo(
                        ok = m["ok"] as? Boolean ?: false,
                        protocolVersion = m["protocol_version"] as? String ?: "",
                        hostId = m["host_id"] as? String ?: "",
                        tlsConfigured = m["tls_configured"] as? Boolean ?: false,
                        clipboardOptInEnabled = m["clipboard_opt_in_enabled"] as? Boolean ?: false,
                        streamingEngineControlOnly = m["streaming_engine_control_only"] as? Boolean ?: true,
                        publicWanRelayActive = m["public_wan_relay_active"] as? Boolean ?: false
                    )
                )
            }
        }
    }

    fun confirmPairing(
        config: ControlPlaneEndpointConfig,
        qr: ControlPlaneQrUri,
        pairingPin: String,
        deviceId: String,
        deviceName: String,
        engineMode: String = "gaming",
        deviceType: String = "android"
    ): ControlPlaneResult<ControlPlanePairedOutcome> {
        if (deviceId.isBlank() || deviceName.isBlank() || pairingPin.isBlank()) {
            return ControlPlaneResult.Failure("bad_request", "Device ID, name, and PIN are required.")
        }
        val ch = PairingChallenge(
            challengeId = qr.challengeId,
            hostId = qr.hostId,
            hostFingerprintSha256 = qr.hostFingerprintSha256,
            nonceHex = qr.nonceHex,
            issuedAtEpochSecs = 0L,
            expiresAtEpochSecs = qr.expiresAtSecs
        )
        val proofHex = PairingAuthManager.computeProof(pairingPin, ch, deviceId.trim())
        val pubIdentityFp = PairingAuthManager.sha256Hex(deviceId.trim().toByteArray(Charsets.UTF_8))
        val body = SimpleJson.stringifyObject(
            mapOf(
                "challenge_id" to qr.challengeId,
                "host_fingerprint_sha256" to qr.hostFingerprintSha256,
                "device_id" to deviceId.trim(),
                "device_name" to deviceName.trim(),
                "device_type" to deviceType,
                "public_identity_sha256" to pubIdentityFp,
                "proof_hmac_hex" to proofHex,
                "engine_mode" to engineMode
            )
        )
        return when (val r = callJson(config, "POST", "/api/v1/pairing/confirm", null, body, listOf(pairingPin))) {
            is ControlPlaneResult.Failure -> r
            is ControlPlaneResult.Success -> {
                val m = r.value
                val dev = parseDevice(m["device"])
                val sess = parseSession(m["session"])
                val token = m["session_token"] as? String
                if (dev == null || sess == null || token.isNullOrBlank()) {
                    ControlPlaneResult.Failure("malformed_response", "Invalid pairing response payload from Control Plane.")
                } else {
                    ControlPlaneResult.Success(
                        ControlPlanePairedOutcome(
                            device = dev,
                            session = sess,
                            sessionToken = token,
                            streamingEngineProxied = m["streaming_engine_proxied"] as? Boolean ?: false
                        )
                    )
                }
            }
        }
    }

    fun getCurrentSession(
        config: ControlPlaneEndpointConfig,
        sessionToken: String
    ): ControlPlaneResult<ControlPlaneCurrentSession> {
        return when (val r = callJson(config, "GET", "/api/v1/sessions/current", sessionToken, null, listOf(sessionToken))) {
            is ControlPlaneResult.Failure -> r
            is ControlPlaneResult.Success -> {
                val dev = parseDevice(r.value["device"])
                val sess = parseSession(r.value["session"])
                if (dev == null || sess == null) {
                    ControlPlaneResult.Failure("malformed_response", "Invalid /sessions/current JSON payload.")
                } else {
                    ControlPlaneResult.Success(ControlPlaneCurrentSession(dev, sess))
                }
            }
        }
    }

    fun disconnectSession(
        config: ControlPlaneEndpointConfig,
        sessionId: String,
        sessionToken: String
    ): ControlPlaneResult<Boolean> {
        return when (val r = callJson(
            config,
            "POST",
            "/api/v1/sessions/${sessionId.trim()}/disconnect",
            sessionToken,
            "{}",
            listOf(sessionToken)
        )) {
            is ControlPlaneResult.Failure -> r
            is ControlPlaneResult.Success -> ControlPlaneResult.Success(r.value["ok"] as? Boolean ?: true)
        }
    }

    fun reconnectSession(
        config: ControlPlaneEndpointConfig,
        adminToken: String,
        sessionId: String,
        deviceId: String
    ): ControlPlaneResult<Pair<ControlPlaneSessionInfo, String>> {
        val body = SimpleJson.stringifyObject(mapOf("device_id" to deviceId.trim()))
        return when (val r = callJson(
            config,
            "POST",
            "/api/v1/sessions/${sessionId.trim()}/reconnect",
            adminToken,
            body,
            listOf(adminToken)
        )) {
            is ControlPlaneResult.Failure -> r
            is ControlPlaneResult.Success -> {
                val sess = parseSession(r.value["session"])
                val tok = r.value["session_token"] as? String
                if (sess == null || tok.isNullOrBlank()) {
                    ControlPlaneResult.Failure("malformed_response", "Invalid reconnect response payload.")
                } else {
                    ControlPlaneResult.Success(sess to tok)
                }
            }
        }
    }

    fun authorizeClipboard(
        config: ControlPlaneEndpointConfig,
        sessionToken: String,
        content: String
    ): ControlPlaneResult<Boolean> {
        val body = SimpleJson.stringifyObject(mapOf("content" to content))
        return when (val r = callJson(
            config,
            "POST",
            "/api/v1/clipboard/authorize",
            sessionToken,
            body,
            listOf(sessionToken)
        )) {
            is ControlPlaneResult.Failure -> r
            is ControlPlaneResult.Success -> ControlPlaneResult.Success(r.value["ok"] as? Boolean ?: false)
        }
    }

    fun revokeDevice(
        config: ControlPlaneEndpointConfig,
        adminToken: String,
        deviceId: String
    ): ControlPlaneResult<Boolean> {
        return when (val r = callJson(
            config,
            "POST",
            "/api/v1/devices/${deviceId.trim()}/revoke",
            adminToken,
            "{}",
            listOf(adminToken)
        )) {
            is ControlPlaneResult.Failure -> r
            is ControlPlaneResult.Success -> ControlPlaneResult.Success(r.value["revoked"] as? Boolean ?: false)
        }
    }

    fun getWanStatus(
        config: ControlPlaneEndpointConfig,
        sessionToken: String
    ): ControlPlaneResult<Map<String, Any?>> {
        return callJson(
            config,
            "GET",
            "/api/v1/wan/status",
            sessionToken,
            null,
            listOf(sessionToken)
        )
    }

    fun authorizeWanSession(
        config: ControlPlaneEndpointConfig,
        sessionToken: String,
        overlayIp: String,
        profilePreset: String = "balanced",
        peerPublicKey: String? = null
    ): ControlPlaneResult<Map<String, Any?>> {
        val payload = linkedMapOf<String, Any?>(
            "overlay_ip" to overlayIp.trim(),
            "streaming_mode" to "secure_wan",
            "profile_preset" to profilePreset
        )
        peerPublicKey?.trim()?.takeIf { it.isNotEmpty() }?.let {
            payload["peer_public_key"] = it
        }
        val body = SimpleJson.stringifyObject(payload)
        return callJson(
            config,
            "POST",
            "/api/v1/wan/authorize-session",
            sessionToken,
            body,
            listOf(sessionToken)
        )
    }

    fun disconnectWanSession(
        config: ControlPlaneEndpointConfig,
        sessionToken: String
    ): ControlPlaneResult<Map<String, Any?>> {
        return callJson(
            config,
            "POST",
            "/api/v1/wan/disconnect",
            sessionToken,
            "{}",
            listOf(sessionToken)
        )
    }

    private fun callJson(
        config: ControlPlaneEndpointConfig,
        method: String,
        path: String,
        bearerToken: String?,
        jsonBody: String?,
        secretsToRedact: List<String> = emptyList()
    ): ControlPlaneResult<Map<String, Any?>> {
        connectionState = if (connectionState == ControlPlaneConnectionState.CONNECTED) {
            ControlPlaneConnectionState.RECONNECTING
        } else {
            ControlPlaneConnectionState.CONNECTING
        }
        val transportRes = transport.request(config, method, path, bearerToken, jsonBody)
        val resp = transportRes.getOrElse { err ->
            connectionState = ControlPlaneConnectionState.FAILED
            val msg = sanitizeSecrets(err.message ?: err.javaClass.simpleName, secretsToRedact)
            val isCertPin = err is CertPinMismatchException ||
                msg.contains("fingerprint mismatch", ignoreCase = true) ||
                msg.contains("certificate", ignoreCase = true)
            val isTimeout = err is SocketTimeoutException || msg.contains("timed out", ignoreCase = true)
            val code = when {
                isCertPin -> "certificate_pin_error"
                isTimeout -> "timeout"
                err is IOException -> "network_error"
                else -> "bad_request"
            }
            return ControlPlaneResult.Failure(
                code = code,
                message = msg,
                isCertPinError = isCertPin,
                isTimeout = isTimeout
            )
        }

        val proto = resp.protocolHeader.orEmpty()
        if (proto != ControlPlaneEndpointConfig.PROTOCOL_VERSION) {
            connectionState = ControlPlaneConnectionState.FAILED
            return ControlPlaneResult.Failure(
                code = "protocol_mismatch",
                message = "Unsupported Control Plane protocol version '$proto'.",
                httpStatus = resp.statusCode
            )
        }

        val parsed = SimpleJson.parseObject(resp.body)
        if (parsed == null) {
            connectionState = ControlPlaneConnectionState.FAILED
            return ControlPlaneResult.Failure(
                code = "malformed_response",
                message = "Malformed JSON response from Control Plane (HTTP ${resp.statusCode}).",
                httpStatus = resp.statusCode
            )
        }

        if (resp.statusCode in 200..299) {
            connectionState = ControlPlaneConnectionState.CONNECTED
            return ControlPlaneResult.Success(parsed)
        }

        connectionState = ControlPlaneConnectionState.FAILED
        val serverMsg = sanitizeSecrets(
            (parsed["message"] as? String).orEmpty().ifBlank { "Control Plane rejected request (HTTP ${resp.statusCode})" },
            secretsToRedact
        )
        val code = when (resp.statusCode) {
            401 -> "unauthorized"
            403 -> "forbidden"
            404 -> "not_found"
            409 -> "conflict"
            410 -> "expired"
            429 -> "rate_limited"
            else -> "bad_request"
        }
        return ControlPlaneResult.Failure(
            code = code,
            message = serverMsg,
            httpStatus = resp.statusCode,
            isAuthError = resp.statusCode == 401 || resp.statusCode == 403
        )
    }

    @Suppress("UNCHECKED_CAST")
    private fun parseDevice(raw: Any?): ControlPlaneDeviceInfo? {
        val m = raw as? Map<String, Any?> ?: return null
        val id = m["device_id"] as? String ?: return null
        val name = m["device_name"] as? String ?: id
        val type = m["device_type"] as? String ?: "android"
        val hostId = m["host_id"] as? String ?: ""
        val revoked = m["revoked"] as? Boolean ?: false
        val permMap = m["permissions"] as? Map<String, Any?> ?: emptyMap()
        val perms = ControlPlaneDevicePermissions(
            view = permMap["view"] as? Boolean ?: true,
            input = permMap["input"] as? Boolean ?: true,
            audio = permMap["audio"] as? Boolean ?: true,
            files = permMap["files"] as? Boolean ?: false,
            clipboard = permMap["clipboard"] as? Boolean ?: false,
            gamepad = permMap["gamepad"] as? Boolean ?: false,
            systemActions = permMap["system_actions"] as? Boolean ?: false
        )
        val folders = (m["allowed_folders"] as? List<Any?>)?.mapNotNull { it as? String } ?: emptyList()
        return ControlPlaneDeviceInfo(id, name, type, hostId, revoked, perms, folders)
    }

    @Suppress("UNCHECKED_CAST")
    private fun parseSession(raw: Any?): ControlPlaneSessionInfo? {
        val m = raw as? Map<String, Any?> ?: return null
        val sid = m["session_id"] as? String ?: return null
        val did = m["device_id"] as? String ?: return null
        return ControlPlaneSessionInfo(
            sessionId = sid,
            deviceId = did,
            engineMode = m["engine_mode"] as? String ?: "gaming",
            protocolVersion = m["protocol_version"] as? String ?: "",
            createdAtSecs = (m["created_at_secs"] as? Number)?.toLong() ?: 0L,
            lastActivitySecs = (m["last_activity_secs"] as? Number)?.toLong() ?: 0L,
            expiresAtSecs = (m["expires_at_secs"] as? Number)?.toLong() ?: 0L,
            state = m["state"] as? String ?: "active"
        )
    }

    companion object {
        fun parseQrPairingUri(uri: String): ControlPlaneQrUri? {
            val trimmed = uri.trim()
            val lower = trimmed.lowercase()
            if (!lower.startsWith("nexadesk-pair://v1?")) return null
            if (lower.contains("pin=") || lower.contains("secret=") || lower.contains("token=")) {
                return null
            }
            val query = trimmed.substringAfter('?')
            val params = query.split('&').mapNotNull { part ->
                val k = part.substringBefore('=')
                val v = part.substringAfter('=', "")
                if (k.isBlank()) null else k to runCatching { URLDecoder.decode(v, "UTF-8") }.getOrElse { v }
            }.toMap()
            val hostId = params["host_id"]?.takeIf { it.isNotBlank() } ?: return null
            val hostName = params["host_name"]?.takeIf { it.isNotBlank() } ?: hostId
            val lanIp = params["ip"] ?: params["lan_ip"] ?: return null
            val fp = params["fp"]?.lowercase()?.takeIf { Regex("^[0-9a-f]{64}$").matches(it) } ?: return null
            val challengeId = params["challenge_id"]?.takeIf { it.isNotBlank() } ?: return null
            val nonceHex = params["nonce"]?.takeIf { it.isNotBlank() } ?: return null
            val exp = params["exp"]?.toLongOrNull() ?: return null
            return ControlPlaneQrUri(hostId, hostName, lanIp, fp, challengeId, nonceHex, exp)
        }

        fun sanitizeSecrets(raw: String, secrets: List<String> = emptyList()): String {
            var out = raw.replace(Regex("""(pin=|PIN=|password=|token=|Bearer\s+)[^\s,;]+"""), "$1[REDACTED]")
            for (s in secrets) {
                val trimmed = s.trim()
                if (trimmed.isNotEmpty()) {
                    out = out.replace(trimmed, "[REDACTED_SECRET]")
                }
            }
            return out
        }
    }
}
