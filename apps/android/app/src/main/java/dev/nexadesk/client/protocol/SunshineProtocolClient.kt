package dev.nexadesk.client.protocol

import dev.nexadesk.client.discovery.HostAddressValidation
import dev.nexadesk.client.discovery.HostAddressValidator
import dev.nexadesk.client.security.ClientIdentityMaterial
import dev.nexadesk.client.security.TrustedHostRecord
import org.w3c.dom.Element
import java.io.ByteArrayInputStream
import java.io.IOException
import java.net.HttpURLConnection
import java.net.Proxy
import java.net.Socket
import java.net.URL
import java.security.MessageDigest
import java.security.Principal
import java.security.PrivateKey
import java.security.SecureRandom
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import java.util.Base64
import java.util.UUID
import javax.net.ssl.HostnameVerifier
import javax.net.ssl.HttpsURLConnection
import javax.net.ssl.KeyManager
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLPeerUnverifiedException
import javax.net.ssl.TrustManager
import javax.net.ssl.X509KeyManager
import javax.net.ssl.X509TrustManager
import javax.xml.XMLConstants
import javax.xml.parsers.DocumentBuilderFactory

data class SunshineServerInfo(
    val hostname: String,
    val uniqueId: String,
    val appVersion: String,
    val majorVersion: Int,
    val state: String,
    val currentGameId: Int,
    val httpsPort: Int,
    val externalPort: Int,
    val macAddress: String,
    val paired: Boolean,
    val maxLumaPixelsHevc: Long
) {
    val isStreamingActive: Boolean
        get() = currentGameId > 0 || state.endsWith("_BUSY", ignoreCase = true)
}

data class SunshineAppEntry(
    val id: String,
    val title: String,
    val isHdrSupported: Boolean
)

sealed class HostProbeOutcome {
    data class Reachable(val info: SunshineServerInfo, val rttMs: Long) : HostProbeOutcome()
    data class Unreachable(val reason: String) : HostProbeOutcome()
}

sealed class GameStreamPairOutcome {
    data class Paired(val record: TrustedHostRecord) : GameStreamPairOutcome()
    data class PinRejected(val reason: String) : GameStreamPairOutcome()
    data class HostIdentityMismatch(val expectedSha256: String, val actualSha256: String) : GameStreamPairOutcome()
    data class SignatureMitmDetected(val reason: String) : GameStreamPairOutcome()
    data object PairingInProgressOnHost : GameStreamPairOutcome()
    data class NetworkError(val reason: String) : GameStreamPairOutcome()
}

sealed class HostControlOutcome {
    data class Synced(
        val serverInfo: SunshineServerInfo,
        val apps: List<SunshineAppEntry>,
        val rttMs: Long,
        val appsWarning: String? = null
    ) : HostControlOutcome()
    data class Failed(val reason: String, val isAuthOrCertFailure: Boolean = false) : HostControlOutcome()
}

/**
 * XXE-hardened XML parser for GameStream `/serverinfo`, `/pair`, `/applist`, `/cancel`, `/unpair` responses.
 */
object SunshineXmlParser {
    private fun secureDocumentBuilderFactory(): DocumentBuilderFactory =
        DocumentBuilderFactory.newInstance().apply {
            isNamespaceAware = false
            isExpandEntityReferences = false
            runCatching { setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true) }
            runCatching { setFeature("http://apache.org/xml/features/disallow-doctype-decl", true) }
            runCatching { setFeature("http://xml.org/sax/features/external-general-entities", false) }
            runCatching { setFeature("http://xml.org/sax/features/external-parameter-entities", false) }
        }

    fun parseRootElement(xml: String): Element? = runCatching {
        val builder = secureDocumentBuilderFactory().newDocumentBuilder()
        builder.parse(ByteArrayInputStream(xml.trim().toByteArray(Charsets.UTF_8))).documentElement
    }.getOrNull()

    fun getTagText(root: Element, tagName: String): String? {
        val nodes = root.getElementsByTagName(tagName)
        if (nodes.length == 0) return null
        return nodes.item(0)?.textContent?.trim()
    }

    private fun parseStatusCodeAttr(root: Element): Int {
        val raw = root.getAttribute("status_code").trim()
        if (raw.isEmpty()) return 200
        return raw.toIntOrNull() ?: -1
    }

    fun parseRootStatusCode(xml: String): Int {
        val root = parseRootElement(xml) ?: return -1
        return parseStatusCodeAttr(root)
    }

    fun parseXmlString(xml: String, tagName: String): String? {
        val root = parseRootElement(xml) ?: return null
        return getTagText(root, tagName)
    }

    fun parseServerInfo(xml: String): SunshineServerInfo? {
        val root = parseRootElement(xml) ?: return null
        val statusCode = parseStatusCodeAttr(root)
        if (statusCode != 200) return null

        val uniqueId = getTagText(root, "uniqueid")?.takeIf { it.isNotEmpty() } ?: return null
        val hostname = getTagText(root, "hostname").orEmpty().ifBlank { "Windows Host" }
        val appVersion = getTagText(root, "appversion").orEmpty().ifBlank { "7.1.0.0" }
        val majorVersion = appVersion.substringBefore('.').toIntOrNull() ?: 7
        val state = getTagText(root, "state").orEmpty()
        val currentGame = getTagText(root, "currentgame")?.toIntOrNull() ?: 0
        val httpsPort = getTagText(root, "HttpsPort")?.toIntOrNull() ?: 47984
        val externalPort = getTagText(root, "ExternalPort")?.toIntOrNull() ?: 47989
        val mac = getTagText(root, "mac").orEmpty()
        val paired = getTagText(root, "PairStatus") == "1"
        val maxHevc = getTagText(root, "MaxLumaPixelsHEVC")?.toLongOrNull() ?: 0L

        return SunshineServerInfo(
            hostname = hostname,
            uniqueId = uniqueId,
            appVersion = appVersion,
            majorVersion = majorVersion,
            state = state,
            currentGameId = currentGame,
            httpsPort = httpsPort,
            externalPort = externalPort,
            macAddress = mac,
            paired = paired,
            maxLumaPixelsHevc = maxHevc
        )
    }

    fun parseAppList(xml: String): List<SunshineAppEntry> {
        val root = parseRootElement(xml) ?: return emptyList()
        val statusCode = parseStatusCodeAttr(root)
        if (statusCode != 200) return emptyList()

        val apps = root.getElementsByTagName("App")
        val list = mutableListOf<SunshineAppEntry>()
        for (i in 0 until apps.length) {
            val el = apps.item(i) as? Element ?: continue
            val id = getTagText(el, "ID")?.takeIf { it.isNotEmpty() } ?: continue
            val title = getTagText(el, "AppTitle").orEmpty().ifBlank { "App $id" }
            val hdr = getTagText(el, "IsHdrSupported") == "1"
            list.add(SunshineAppEntry(id = id, title = title, isHdrSupported = hdr))
        }
        return list
    }
}

interface SunshineHttpTransport {
    fun httpGet(ip: String, port: Int, pathAndQuery: String, readTimeoutMs: Int = 7_000): HttpCallResult
    fun httpsGet(
        ip: String,
        httpsPort: Int,
        pathAndQuery: String,
        identity: ClientIdentityMaterial,
        pinnedServerCert: X509Certificate,
        readTimeoutMs: Int = 7_000
    ): HttpCallResult
}

sealed class HttpCallResult {
    data class Success(val body: String, val elapsedMs: Long) : HttpCallResult()
    data class Failure(val reason: String, val isCertificateError: Boolean = false) : HttpCallResult()
}

/**
 * Production GameStream HTTP/HTTPS transport over JDK/Android `HttpURLConnection`/`HttpsURLConnection`.
 * Enforces LAN/CGNAT address validation, Proxy.NO_PROXY, mutual client X.509 RSA auth, and strict
 * SHA-256 server certificate pinning on every HTTPS call.
 */
class RealSunshineHttpTransport : SunshineHttpTransport {
    private fun validateIpOrFail(ip: String): String? {
        return when (val v = HostAddressValidator.validate(ip)) {
            is HostAddressValidation.Valid -> null
            is HostAddressValidation.Invalid -> v.reason
        }
    }

    override fun httpGet(ip: String, port: Int, pathAndQuery: String, readTimeoutMs: Int): HttpCallResult {
        validateIpOrFail(ip)?.let { return HttpCallResult.Failure(it) }
        val started = System.nanoTime()
        var conn: HttpURLConnection? = null
        return try {
            val url = URL("http", ip, port, pathAndQuery)
            conn = (url.openConnection(Proxy.NO_PROXY) as HttpURLConnection).apply {
                connectTimeout = 4_000
                readTimeout = readTimeoutMs
                requestMethod = "GET"
                useCaches = false
            }
            val code = conn.responseCode
            val stream = if (code in 200..299) conn.inputStream else conn.errorStream
            val body = stream?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }.orEmpty()
            val elapsedMs = (System.nanoTime() - started) / 1_000_000L
            if (code !in 200..299 && body.isBlank()) {
                HttpCallResult.Failure("HTTP $code from $ip:$port")
            } else {
                HttpCallResult.Success(body = body, elapsedMs = elapsedMs)
            }
        } catch (e: IOException) {
            HttpCallResult.Failure("Host unreachable at $ip:$port (${e.message ?: e.javaClass.simpleName})")
        } finally {
            conn?.disconnect()
        }
    }

    override fun httpsGet(
        ip: String,
        httpsPort: Int,
        pathAndQuery: String,
        identity: ClientIdentityMaterial,
        pinnedServerCert: X509Certificate,
        readTimeoutMs: Int
    ): HttpCallResult {
        validateIpOrFail(ip)?.let { return HttpCallResult.Failure(it) }
        val started = System.nanoTime()
        var conn: HttpsURLConnection? = null
        return try {
            val clientCert = identity.decodeCertificate()
            val clientKey = identity.decodePrivateKey()
            val sslCtx = buildPinnedSslContext(clientCert, clientKey, pinnedServerCert)
            val url = URL("https", ip, httpsPort, pathAndQuery)
            conn = (url.openConnection(Proxy.NO_PROXY) as HttpsURLConnection).apply {
                sslSocketFactory = sslCtx.socketFactory
                hostnameVerifier = HostnameVerifier { _, session ->
                    try {
                        val peerCerts = session.peerCertificates.filterIsInstance<X509Certificate>().toTypedArray()
                        SunshineCrypto.verifyPinnedServerCert(peerCerts, pinnedServerCert)
                    } catch (_: SSLPeerUnverifiedException) {
                        false
                    }
                }
                connectTimeout = 4_000
                readTimeout = readTimeoutMs
                requestMethod = "GET"
                useCaches = false
            }
            val code = conn.responseCode
            val stream = if (code in 200..299) conn.inputStream else conn.errorStream
            val body = stream?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }.orEmpty()
            val elapsedMs = (System.nanoTime() - started) / 1_000_000L
            if (code !in 200..299 && body.isBlank()) {
                HttpCallResult.Failure("HTTPS $code from $ip:$httpsPort")
            } else {
                HttpCallResult.Success(body = body, elapsedMs = elapsedMs)
            }
        } catch (e: Exception) {
            val isCert = e.message?.contains("Certificate", ignoreCase = true) == true ||
                e.cause is CertificateException
            HttpCallResult.Failure(
                reason = "TLS/HTTPS error at $ip:$httpsPort (${e.message ?: e.javaClass.simpleName})",
                isCertificateError = isCert
            )
        } finally {
            conn?.disconnect()
        }
    }

    companion object {
        fun buildPinnedSslContext(
            clientCert: X509Certificate,
            clientPrivateKey: PrivateKey,
            pinnedServerCert: X509Certificate
        ): SSLContext {
            val km = object : X509KeyManager {
                override fun chooseClientAlias(keyType: Array<out String>?, issuers: Array<out Principal>?, socket: Socket?): String =
                    "NexaDeskClient"
                override fun chooseServerAlias(keyType: String?, issuers: Array<out Principal>?, socket: Socket?): String? = null
                override fun getCertificateChain(alias: String?): Array<X509Certificate> = arrayOf(clientCert)
                override fun getClientAliases(keyType: String?, issuers: Array<out Principal>?): Array<String> = arrayOf("NexaDeskClient")
                override fun getPrivateKey(alias: String?): PrivateKey = clientPrivateKey
                override fun getServerAliases(keyType: String?, issuers: Array<out Principal>?): Array<String>? = null
            }

            val tm = object : X509TrustManager {
                override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf(pinnedServerCert)
                override fun checkClientTrusted(certs: Array<out X509Certificate>?, authType: String?) {
                    throw CertificateException("Client verification unsupported")
                }
                override fun checkServerTrusted(certs: Array<out X509Certificate>?, authType: String?) {
                    if (certs == null || !SunshineCrypto.verifyPinnedServerCert(certs, pinnedServerCert)) {
                        throw CertificateException("Pinned host certificate SHA-256 mismatch")
                    }
                }
            }

            return SSLContext.getInstance("TLS").apply {
                init(arrayOf<KeyManager>(km), arrayOf<TrustManager>(tm), SecureRandom())
            }
        }
    }
}

/**
 * Orchestrates real Sunshine/GameStream discovery probes, 5-step PIN + mutual-TLS pairing,
 * HTTPS `/serverinfo` & `/applist`, `/cancel`, and `/unpair` revocation.
 */
class SunshineProtocolClient(
    private val transport: SunshineHttpTransport
) {
    fun probeHost(ip: String, httpPort: Int = 47989, uniqueId: String = "0123456789abcdef"): HostProbeOutcome {
        val uuid = UUID.randomUUID().toString()
        val res = transport.httpGet(ip, httpPort, "/serverinfo?uniqueid=$uniqueId&uuid=$uuid")
        return when (res) {
            is HttpCallResult.Failure -> HostProbeOutcome.Unreachable(res.reason)
            is HttpCallResult.Success -> {
                val info = SunshineXmlParser.parseServerInfo(res.body)
                    ?: return HostProbeOutcome.Unreachable("Malformed /serverinfo XML from $ip:$httpPort")
                HostProbeOutcome.Reachable(info = info, rttMs = res.elapsedMs)
            }
        }
    }

    fun pairWithHost(
        ip: String,
        httpPort: Int,
        identity: ClientIdentityMaterial,
        pin4: String,
        existingPinnedSha256: String? = null,
        nowEpochSecs: Long = System.currentTimeMillis() / 1000L,
        onPhaseDiagnostic: (String) -> Unit = {}
    ): GameStreamPairOutcome {
        val uniqueId = identity.uniqueIdHex
        val probe = probeHost(ip, httpPort, uniqueId)
        val serverInfo = when (probe) {
            is HostProbeOutcome.Unreachable -> return GameStreamPairOutcome.NetworkError(probe.reason)
            is HostProbeOutcome.Reachable -> probe.info
        }

        val majorVersion = serverInfo.majorVersion
        val clientCert = identity.decodeCertificate()
        val clientKey = identity.decodePrivateKey()
        val clientHexPem = SunshineCrypto.encodeX509AsHexPem(clientCert)

        val salt = SunshineCrypto.generateRandomBytes(16)
        val aesKey = SunshineCrypto.derivePairingAesKey(majorVersion, salt, pin4)

        onPhaseDiagnostic("Waiting for PIN '$pin4' approval on host Sunshine Web UI...")
        val getCertUrl = "/pair?uniqueid=$uniqueId&devicename=roth&updateState=1&phrase=getservercert" +
            "&salt=${SunshineCrypto.bytesToHex(salt)}&clientcert=$clientHexPem"
        // Allow up to 90s for owner to enter the displayed 4-digit PIN on Sunshine host Web UI.
        val getCertRes = transport.httpGet(ip, httpPort, getCertUrl, readTimeoutMs = 90_000)
        val getCertXml = when (getCertRes) {
            is HttpCallResult.Failure -> return GameStreamPairOutcome.NetworkError(getCertRes.reason)
            is HttpCallResult.Success -> getCertRes.body
        }
        if (SunshineXmlParser.parseXmlString(getCertXml, "paired") != "1") {
            return GameStreamPairOutcome.NetworkError("Host rejected getservercert pairing request.")
        }

        val rawPlainCert = SunshineXmlParser.parseXmlString(getCertXml, "plaincert").orEmpty()
        val serverCert = SunshineCrypto.extractPlainCertFromHexOrPem(rawPlainCert)
            ?: run {
                unpairHttpFallback(ip, httpPort, uniqueId)
                return GameStreamPairOutcome.PairingInProgressOnHost
            }

        val serverFingerprint = SunshineCrypto.certificateSha256Hex(serverCert)
        if (!existingPinnedSha256.isNullOrBlank() &&
            !MessageDigest.isEqual(
                existingPinnedSha256.lowercase().toByteArray(Charsets.UTF_8),
                serverFingerprint.toByteArray(Charsets.UTF_8)
            )
        ) {
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.HostIdentityMismatch(
                expectedSha256 = existingPinnedSha256,
                actualSha256 = serverFingerprint
            )
        }

        onPhaseDiagnostic("Verifying encrypted host PIN challenge...")
        val randomChallenge = SunshineCrypto.generateRandomBytes(16)
        val encryptedChallenge = SunshineCrypto.aesEcbZeroPadEncrypt(randomChallenge, aesKey)
        val challengeRes = transport.httpGet(
            ip,
            httpPort,
            "/pair?uniqueid=$uniqueId&devicename=roth&updateState=1&clientchallenge=${SunshineCrypto.bytesToHex(encryptedChallenge)}"
        )
        val challengeXml = when (challengeRes) {
            is HttpCallResult.Failure -> {
                unpairHttpFallback(ip, httpPort, uniqueId)
                return GameStreamPairOutcome.NetworkError(challengeRes.reason)
            }
            is HttpCallResult.Success -> challengeRes.body
        }
        if (SunshineXmlParser.parseXmlString(challengeXml, "paired") != "1") {
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.NetworkError("Host rejected clientchallenge.")
        }

        val challengeRespHex = SunshineXmlParser.parseXmlString(challengeXml, "challengeresponse")
            ?: run {
                unpairHttpFallback(ip, httpPort, uniqueId)
                return GameStreamPairOutcome.NetworkError("Missing challengeresponse from host.")
            }
        val challengeBytes = runCatching { SunshineCrypto.hexToBytes(challengeRespHex) }.getOrElse { err ->
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.NetworkError("Malformed challengeresponse hex from host: ${err.message}")
        }
        val decServerResp = SunshineCrypto.aesEcbZeroPadDecrypt(challengeBytes, aesKey)
        val hashLen = SunshineCrypto.hashLengthByServerMajor(majorVersion)
        if (decServerResp.size < hashLen + 16) {
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.PinRejected("Malformed server challenge length (wrong PIN likely).")
        }
        val serverResponse = decServerResp.copyOfRange(0, hashLen)
        val serverChallenge = decServerResp.copyOfRange(hashLen, hashLen + 16)

        val clientSecret = SunshineCrypto.generateRandomBytes(16)
        val clientRespPayload = serverChallenge + clientCert.signature + clientSecret
        val clientRespHash = SunshineCrypto.hashByServerMajor(majorVersion, clientRespPayload)
        val clientRespEnc = SunshineCrypto.aesEcbZeroPadEncrypt(clientRespHash, aesKey)

        val secretRes = transport.httpGet(
            ip,
            httpPort,
            "/pair?uniqueid=$uniqueId&devicename=roth&updateState=1&serverchallengeresp=${SunshineCrypto.bytesToHex(clientRespEnc)}"
        )
        val secretXml = when (secretRes) {
            is HttpCallResult.Failure -> {
                unpairHttpFallback(ip, httpPort, uniqueId)
                return GameStreamPairOutcome.NetworkError(secretRes.reason)
            }
            is HttpCallResult.Success -> secretRes.body
        }
        if (SunshineXmlParser.parseXmlString(secretXml, "paired") != "1") {
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.PinRejected("Host rejected challenge response (wrong PIN).")
        }

        val serverPairingSecretHex = SunshineXmlParser.parseXmlString(secretXml, "pairingsecret")
            ?: run {
                unpairHttpFallback(ip, httpPort, uniqueId)
                return GameStreamPairOutcome.NetworkError("Missing pairingsecret from host.")
            }
        val serverPairingSecret = runCatching { SunshineCrypto.hexToBytes(serverPairingSecretHex) }.getOrElse { err ->
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.NetworkError("Malformed pairingsecret hex from host: ${err.message}")
        }
        if (serverPairingSecret.size <= 16) {
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.SignatureMitmDetected("Host pairingsecret truncated.")
        }
        val serverSecret = serverPairingSecret.copyOfRange(0, 16)
        val serverSignature = serverPairingSecret.copyOfRange(16, serverPairingSecret.size)

        if (!SunshineCrypto.verifySignature(serverSecret, serverSignature, serverCert)) {
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.SignatureMitmDetected("Host pairing signature verification failed.")
        }

        val expectedServerResponse = SunshineCrypto.hashByServerMajor(
            majorVersion,
            randomChallenge + serverCert.signature + serverSecret
        )
        if (!MessageDigest.isEqual(expectedServerResponse, serverResponse)) {
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.PinRejected("Pairing PIN did not match host PIN.")
        }

        onPhaseDiagnostic("Finalizing mutually-authenticated TLS credential...")
        val clientPairingSecret = clientSecret + SunshineCrypto.signDataSha256Rsa(clientSecret, clientKey)
        val clientSecretRes = transport.httpGet(
            ip,
            httpPort,
            "/pair?uniqueid=$uniqueId&devicename=roth&updateState=1&clientpairingsecret=${SunshineCrypto.bytesToHex(clientPairingSecret)}"
        )
        val clientSecretXml = when (clientSecretRes) {
            is HttpCallResult.Failure -> {
                unpairHttpFallback(ip, httpPort, uniqueId)
                return GameStreamPairOutcome.NetworkError(clientSecretRes.reason)
            }
            is HttpCallResult.Success -> clientSecretRes.body
        }
        if (SunshineXmlParser.parseXmlString(clientSecretXml, "paired") != "1") {
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.NetworkError("Host rejected clientpairingsecret.")
        }

        val pairChallengeRes = transport.httpsGet(
            ip = ip,
            httpsPort = serverInfo.httpsPort,
            pathAndQuery = "/pair?uniqueid=$uniqueId&devicename=roth&updateState=1&phrase=pairchallenge",
            identity = identity,
            pinnedServerCert = serverCert
        )
        val pairChallengeXml = when (pairChallengeRes) {
            is HttpCallResult.Failure -> {
                unpairHttpFallback(ip, httpPort, uniqueId)
                return GameStreamPairOutcome.NetworkError(pairChallengeRes.reason)
            }
            is HttpCallResult.Success -> pairChallengeRes.body
        }
        if (SunshineXmlParser.parseXmlString(pairChallengeXml, "paired") != "1") {
            unpairHttpFallback(ip, httpPort, uniqueId)
            return GameStreamPairOutcome.NetworkError("HTTPS pairchallenge failed.")
        }

        return GameStreamPairOutcome.Paired(
            TrustedHostRecord(
                hostId = serverInfo.uniqueId,
                uniqueId = serverInfo.uniqueId,
                displayName = serverInfo.hostname,
                ipAddress = ip,
                httpPort = httpPort,
                httpsPort = serverInfo.httpsPort,
                serverCertDerB64 = Base64.getEncoder().encodeToString(serverCert.encoded),
                serverCertSha256 = serverFingerprint,
                pairedAtEpochSecs = nowEpochSecs,
                lastSeenEpochSecs = nowEpochSecs,
                revoked = false
            )
        )
    }

    fun syncTrustedHost(
        host: TrustedHostRecord,
        identity: ClientIdentityMaterial
    ): HostControlOutcome {
        val pinnedCert = runCatching { host.decodeServerCertificate() }.getOrNull()
            ?: return HostControlOutcome.Failed("Stored pinned host certificate is invalid.", isAuthOrCertFailure = true)
        val uuid = UUID.randomUUID().toString()
        val infoRes = transport.httpsGet(
            ip = host.ipAddress,
            httpsPort = host.httpsPort,
            pathAndQuery = "/serverinfo?uniqueid=${identity.uniqueIdHex}&uuid=$uuid",
            identity = identity,
            pinnedServerCert = pinnedCert
        )
        val infoOk = when (infoRes) {
            is HttpCallResult.Failure -> return HostControlOutcome.Failed(infoRes.reason, infoRes.isCertificateError)
            is HttpCallResult.Success -> infoRes
        }
        val info = SunshineXmlParser.parseServerInfo(infoOk.body)
            ?: return HostControlOutcome.Failed("Invalid /serverinfo XML over TLS.")
        if (!info.paired) {
            return HostControlOutcome.Failed("Host reports client is no longer paired (PairStatus=0).", isAuthOrCertFailure = true)
        }

        val appsRes = transport.httpsGet(
            ip = host.ipAddress,
            httpsPort = host.httpsPort,
            pathAndQuery = "/applist?uniqueid=${identity.uniqueIdHex}&uuid=${UUID.randomUUID()}",
            identity = identity,
            pinnedServerCert = pinnedCert
        )
        var appsWarning: String? = null
        val apps = when (appsRes) {
            is HttpCallResult.Failure -> {
                appsWarning = "/applist warning: ${appsRes.reason}"
                emptyList()
            }
            is HttpCallResult.Success -> SunshineXmlParser.parseAppList(appsRes.body)
        }
        return HostControlOutcome.Synced(serverInfo = info, apps = apps, rttMs = infoOk.elapsedMs, appsWarning = appsWarning)
    }

    fun cancelActiveStream(host: TrustedHostRecord, identity: ClientIdentityMaterial): Result<Unit> {
        val pinnedCert = host.decodeServerCertificate()
        val res = transport.httpsGet(
            ip = host.ipAddress,
            httpsPort = host.httpsPort,
            pathAndQuery = "/cancel?uniqueid=${identity.uniqueIdHex}&uuid=${UUID.randomUUID()}",
            identity = identity,
            pinnedServerCert = pinnedCert
        )
        return when (res) {
            is HttpCallResult.Failure -> Result.failure(IOException(res.reason))
            is HttpCallResult.Success -> Result.success(Unit)
        }
    }

    fun unpairFromHost(host: TrustedHostRecord, identity: ClientIdentityMaterial) {
        val pinnedCert = runCatching { host.decodeServerCertificate() }.getOrNull()
        if (pinnedCert != null) {
            transport.httpsGet(
                ip = host.ipAddress,
                httpsPort = host.httpsPort,
                pathAndQuery = "/unpair?uniqueid=${identity.uniqueIdHex}&uuid=${UUID.randomUUID()}",
                identity = identity,
                pinnedServerCert = pinnedCert,
                readTimeoutMs = 3_000
            )
        }
        unpairHttpFallback(host.ipAddress, host.httpPort, identity.uniqueIdHex)
    }

    private fun unpairHttpFallback(ip: String, httpPort: Int, uniqueId: String) {
        transport.httpGet(
            ip,
            httpPort,
            "/unpair?uniqueid=$uniqueId&uuid=${UUID.randomUUID()}",
            readTimeoutMs = 3_000
        )
    }
}
