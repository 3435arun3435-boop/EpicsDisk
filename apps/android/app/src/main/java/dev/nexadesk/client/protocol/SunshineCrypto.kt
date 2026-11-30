package dev.nexadesk.client.protocol

import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.math.BigInteger
import java.security.KeyFactory
import java.security.KeyPair
import java.security.KeyPairGenerator
import java.security.MessageDigest
import java.security.PrivateKey
import java.security.SecureRandom
import java.security.Signature
import java.security.cert.CertificateFactory
import java.security.cert.X509Certificate
import java.security.spec.PKCS8EncodedKeySpec
import java.util.Locale
import javax.crypto.Cipher
import javax.crypto.spec.SecretKeySpec

/**
 * Clean-room implementation of RSA-2048 X.509 certificate generation and GameStream/Sunshine
 * pairing cryptographic primitives over standard JDK/Android JCA providers.
 */
object SunshineCrypto {
    private val secureRandom = SecureRandom()

    fun generateRandomBytes(count: Int): ByteArray = ByteArray(count).also { secureRandom.nextBytes(it) }

    fun generateRandomPin4(): String = String.format(
        Locale.ROOT,
        "%d%d%d%d",
        secureRandom.nextInt(10),
        secureRandom.nextInt(10),
        secureRandom.nextInt(10),
        secureRandom.nextInt(10)
    )

    fun generateUniqueId16Hex(): String = bytesToHex(generateRandomBytes(8))

    fun bytesToHex(bytes: ByteArray): String =
        bytes.joinToString("") { "%02x".format(Locale.ROOT, it) }

    fun hexToBytes(hex: String): ByteArray {
        val clean = hex.trim()
        require(clean.length % 2 == 0) { "Invalid hex length: ${clean.length}" }
        return ByteArray(clean.length / 2) { idx ->
            clean.substring(idx * 2, idx * 2 + 2).toInt(16).toByte()
        }
    }

    fun sha256(bytes: ByteArray): ByteArray = MessageDigest.getInstance("SHA-256").digest(bytes)

    fun sha1(bytes: ByteArray): ByteArray = MessageDigest.getInstance("SHA-1").digest(bytes)

    fun sha256Hex(bytes: ByteArray): String = bytesToHex(sha256(bytes))

    fun certificateSha256Hex(cert: X509Certificate): String = sha256Hex(cert.encoded)

    fun hashByServerMajor(majorVersion: Int, data: ByteArray): ByteArray =
        if (majorVersion >= 7) sha256(data) else sha1(data)

    fun hashLengthByServerMajor(majorVersion: Int): Int = if (majorVersion >= 7) 32 else 20

    fun derivePairingAesKey(majorVersion: Int, salt: ByteArray, pin: String): ByteArray {
        val combined = salt + pin.trim().toByteArray(Charsets.UTF_8)
        return hashByServerMajor(majorVersion, combined).copyOf(16)
    }

    /**
     * Encrypts using AES-128-ECB with zero-padding to 16-byte blocks per GameStream specification.
     */
    fun aesEcbZeroPadEncrypt(input: ByteArray, aesKey16: ByteArray): ByteArray {
        require(aesKey16.size == 16) { "AES-128 key must be 16 bytes" }
        val blockRoundedSize = (input.size + 15) and 15.inv()
        val padded = input.copyOf(blockRoundedSize.coerceAtLeast(16))
        val cipher = Cipher.getInstance("AES/ECB/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, SecretKeySpec(aesKey16, "AES"))
        return cipher.doFinal(padded)
    }

    fun aesEcbZeroPadDecrypt(encrypted: ByteArray, aesKey16: ByteArray): ByteArray {
        require(aesKey16.size == 16) { "AES-128 key must be 16 bytes" }
        val cipher = Cipher.getInstance("AES/ECB/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, SecretKeySpec(aesKey16, "AES"))
        return cipher.doFinal(encrypted)
    }

    fun signDataSha256Rsa(data: ByteArray, privateKey: PrivateKey): ByteArray {
        val sig = Signature.getInstance("SHA256withRSA")
        sig.initSign(privateKey)
        sig.update(data)
        return sig.sign()
    }

    fun verifySignature(data: ByteArray, signatureBytes: ByteArray, cert: X509Certificate): Boolean =
        try {
            val sig = Signature.getInstance(cert.sigAlgName)
            sig.initVerify(cert.publicKey)
            sig.update(data)
            sig.verify(signatureBytes)
        } catch (_: Exception) {
            false
        }

    fun decodeX509CertificateDer(derBytes: ByteArray): X509Certificate {
        val cf = CertificateFactory.getInstance("X.509")
        return cf.generateCertificate(ByteArrayInputStream(derBytes)) as X509Certificate
    }

    fun decodePkcs8PrivateKey(pkcs8Bytes: ByteArray): PrivateKey =
        KeyFactory.getInstance("RSA").generatePrivate(PKCS8EncodedKeySpec(pkcs8Bytes))

    /**
     * Parses Sunshine's hex-encoded PEM certificate returned inside `<plaincert>` XML tag.
     */
    fun extractPlainCertFromHexOrPem(rawPlainCert: String): X509Certificate? {
        val trimmed = rawPlainCert.trim()
        if (trimmed.isEmpty()) return null
        val bytes = if (trimmed.contains("BEGIN CERTIFICATE")) {
            trimmed.toByteArray(Charsets.UTF_8)
        } else {
            runCatching { hexToBytes(trimmed) }.getOrNull() ?: return null
        }
        return runCatching {
            val cf = CertificateFactory.getInstance("X.509")
            cf.generateCertificate(ByteArrayInputStream(bytes)) as X509Certificate
        }.getOrNull()
    }

    fun encodeX509AsHexPem(cert: X509Certificate): String {
        val b64 = java.util.Base64.getMimeEncoder(64, "\n".toByteArray(Charsets.US_ASCII))
            .encodeToString(cert.encoded)
        val pem = "-----BEGIN CERTIFICATE-----\n$b64\n-----END CERTIFICATE-----\n"
        return bytesToHex(pem.toByteArray(Charsets.US_ASCII))
    }

    fun verifyPinnedServerCert(peerCerts: Array<out X509Certificate>, expectedPinnedCert: X509Certificate): Boolean {
        if (peerCerts.size != 1) return false
        return MessageDigest.isEqual(
            sha256(peerCerts[0].encoded),
            sha256(expectedPinnedCert.encoded)
        )
    }
}

/**
 * Pure Kotlin ASN.1 DER X.509 v3 RSA-2048 self-signed certificate builder.
 * Works cleanly across Android API 26+ and standard JVM 17 unit tests without BouncyCastle.
 */
object ClientCertificateBuilder {
    data class GeneratedIdentity(
        val keyPair: KeyPair,
        val certificate: X509Certificate
    )

    fun generateRsa2048SelfSigned(commonName: String = "NexaDeskClient"): GeneratedIdentity {
        val kpg = KeyPairGenerator.getInstance("RSA")
        kpg.initialize(2048)
        val keyPair = kpg.generateKeyPair()

        // OIDs
        val oidSha256WithRsa = oid(1, 2, 840, 113549, 1, 1, 11)
        val oidCommonName = oid(2, 5, 4, 3)

        val algId = derSequence(oidSha256WithRsa + derNull())
        val cnAttr = derSet(derSequence(oidCommonName + derUtf8String(commonName)))
        val name = derSequence(cnAttr)

        // Serial: positive 64-bit random integer
        val serialBytes = SunshineCrypto.generateRandomBytes(8)
        serialBytes[0] = (serialBytes[0].toInt() and 0x7F).toByte()
        if (serialBytes[0].toInt() == 0) serialBytes[0] = 0x01
        val serial = derInteger(BigInteger(1, serialBytes))

        val validity = derSequence(
            derUtcTime("250101000000Z") + derUtcTime("491231235959Z")
        )

        val versionField = derExplicitTag(0, derInteger(BigInteger.valueOf(2))) // v3
        val subjectPublicKeyInfo = keyPair.public.encoded

        val tbsCert = derSequence(
            versionField + serial + algId + name + validity + name + subjectPublicKeyInfo
        )

        val sig = Signature.getInstance("SHA256withRSA")
        sig.initSign(keyPair.private)
        sig.update(tbsCert)
        val signatureBytes = sig.sign()

        val fullCertDer = derSequence(tbsCert + algId + derBitString(signatureBytes))
        val parsedCert = SunshineCrypto.decodeX509CertificateDer(fullCertDer)
        return GeneratedIdentity(keyPair = keyPair, certificate = parsedCert)
    }

    private fun derLength(len: Int): ByteArray {
        if (len < 0x80) return byteArrayOf(len.toByte())
        val out = ByteArrayOutputStream()
        var temp = len
        val stack = mutableListOf<Byte>()
        while (temp > 0) {
            stack.add((temp and 0xFF).toByte())
            temp = temp ushr 8
        }
        out.write(0x80 or stack.size)
        for (i in stack.indices.reversed()) {
            out.write(stack[i].toInt())
        }
        return out.toByteArray()
    }

    private fun derTlv(tag: Int, body: ByteArray): ByteArray {
        val out = ByteArrayOutputStream()
        out.write(tag)
        out.write(derLength(body.size))
        out.write(body)
        return out.toByteArray()
    }

    private fun derSequence(body: ByteArray): ByteArray = derTlv(0x30, body)
    private fun derSet(body: ByteArray): ByteArray = derTlv(0x31, body)
    private fun derExplicitTag(tagNo: Int, body: ByteArray): ByteArray = derTlv(0xA0 or tagNo, body)
    private fun derNull(): ByteArray = byteArrayOf(0x05, 0x00)
    private fun derInteger(value: BigInteger): ByteArray = derTlv(0x02, value.toByteArray())
    private fun derUtf8String(value: String): ByteArray = derTlv(0x0C, value.toByteArray(Charsets.UTF_8))
    private fun derUtcTime(value: String): ByteArray = derTlv(0x17, value.toByteArray(Charsets.US_ASCII))
    private fun derBitString(bytes: ByteArray): ByteArray = derTlv(0x03, byteArrayOf(0x00) + bytes)

    private fun oid(vararg arcs: Int): ByteArray {
        val out = ByteArrayOutputStream()
        out.write(arcs[0] * 40 + arcs[1])
        for (i in 2 until arcs.size) {
            var v = arcs[i]
            val enc = mutableListOf<Byte>()
            enc.add((v and 0x7F).toByte())
            v = v ushr 7
            while (v > 0) {
                enc.add(((v and 0x7F) or 0x80).toByte())
                v = v ushr 7
            }
            for (j in enc.indices.reversed()) out.write(enc[j].toInt())
        }
        return derTlv(0x06, out.toByteArray())
    }
}
