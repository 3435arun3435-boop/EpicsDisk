package dev.nexadesk.client.security

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import dev.nexadesk.client.model.StreamQualityConfig
import dev.nexadesk.client.protocol.ClientCertificateBuilder
import dev.nexadesk.client.protocol.SunshineCrypto
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.File
import java.nio.file.AtomicMoveNotSupportedException
import java.nio.file.Files
import java.nio.file.StandardCopyOption
import java.security.KeyStore
import java.security.PrivateKey
import java.security.cert.X509Certificate
import java.util.Base64
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec

interface SecretBoxCipher {
    fun encrypt(plaintext: ByteArray): ByteArray
    fun decrypt(ciphertext: ByteArray): ByteArray
}

class VaultIntegrityException(message: String, cause: Throwable? = null) : IllegalStateException(message, cause)

/**
 * Hardware/OS-backed AES-256-GCM encryption via Android Keystore (`AndroidKeyStore`).
 * Key material never leaves the Android Keystore; ciphertexts store random 12-byte IV + GCM tag.
 */
class AndroidKeyStoreAesGcmCipher(
    private val keyAlias: String = DEFAULT_KEY_ALIAS
) : SecretBoxCipher {
    private fun getOrCreateKey(): SecretKey {
        val ks = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }
        val existing = ks.getKey(keyAlias, null) as? SecretKey
        if (existing != null) return existing

        val spec = KeyGenParameterSpec.Builder(
            keyAlias,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
        )
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .setRandomizedEncryptionRequired(true)
            .build()

        val keyGen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEYSTORE)
        keyGen.init(spec)
        return keyGen.generateKey()
    }

    override fun encrypt(plaintext: ByteArray): ByteArray {
        val cipher = Cipher.getInstance(AES_GCM_TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, getOrCreateKey())
        val iv = cipher.iv
        val sealed = cipher.doFinal(plaintext)
        return ByteArrayOutputStream().use { out ->
            DataOutputStream(out).use { dos ->
                dos.write(MAGIC_HEADER)
                dos.writeByte(iv.size)
                dos.write(iv)
                dos.writeInt(sealed.size)
                dos.write(sealed)
            }
            out.toByteArray()
        }
    }

    override fun decrypt(ciphertext: ByteArray): ByteArray =
        unwrapAesGcmPayload(ciphertext) { iv, sealed ->
            val cipher = Cipher.getInstance(AES_GCM_TRANSFORMATION)
            cipher.init(Cipher.DECRYPT_MODE, getOrCreateKey(), GCMParameterSpec(128, iv))
            cipher.doFinal(sealed)
        }

    companion object {
        const val ANDROID_KEYSTORE = "AndroidKeyStore"
        const val DEFAULT_KEY_ALIAS = "nexadesk_client_vault_v1"
        const val AES_GCM_TRANSFORMATION = "AES/GCM/NoPadding"
        val MAGIC_HEADER = byteArrayOf('N'.code.toByte(), 'D'.code.toByte(), 'V'.code.toByte(), '1'.code.toByte())
    }
}

/**
 * Pure-JVM AES-256-GCM cipher used in automated unit tests to verify real AEAD persistence,
 * key reloading, and ciphertext tamper rejection without requiring Android Keystore hardware.
 */
class JvmAesGcmCipher(keyBytes32: ByteArray) : SecretBoxCipher {
    private val key: SecretKey = SecretKeySpec(keyBytes32.copyOf(32), "AES")

    override fun encrypt(plaintext: ByteArray): ByteArray {
        val iv = SunshineCrypto.generateRandomBytes(12)
        val cipher = Cipher.getInstance(AndroidKeyStoreAesGcmCipher.AES_GCM_TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, key, GCMParameterSpec(128, iv))
        val sealed = cipher.doFinal(plaintext)
        return ByteArrayOutputStream().use { out ->
            DataOutputStream(out).use { dos ->
                dos.write(AndroidKeyStoreAesGcmCipher.MAGIC_HEADER)
                dos.writeByte(iv.size)
                dos.write(iv)
                dos.writeInt(sealed.size)
                dos.write(sealed)
            }
            out.toByteArray()
        }
    }

    override fun decrypt(ciphertext: ByteArray): ByteArray =
        unwrapAesGcmPayload(ciphertext) { iv, sealed ->
            val cipher = Cipher.getInstance(AndroidKeyStoreAesGcmCipher.AES_GCM_TRANSFORMATION)
            cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, iv))
            cipher.doFinal(sealed)
        }
}

private fun unwrapAesGcmPayload(
    ciphertext: ByteArray,
    decryptBlock: (iv: ByteArray, sealed: ByteArray) -> ByteArray
): ByteArray {
    try {
        DataInputStream(ByteArrayInputStream(ciphertext)).use { dis ->
            val magic = ByteArray(4)
            dis.readFully(magic)
            if (!magic.contentEquals(AndroidKeyStoreAesGcmCipher.MAGIC_HEADER)) {
                throw VaultIntegrityException("Unrecognized vault header")
            }
            val ivLen = dis.readUnsignedByte()
            if (ivLen !in 12..16) {
                throw VaultIntegrityException("Invalid AES-GCM IV length: $ivLen")
            }
            val iv = ByteArray(ivLen)
            dis.readFully(iv)
            val sealedLen = dis.readInt()
            if (sealedLen <= 16 || sealedLen > ciphertext.size) {
                throw VaultIntegrityException("Corrupted sealed vault size: $sealedLen")
            }
            val sealed = ByteArray(sealedLen)
            dis.readFully(sealed)
            return decryptBlock(iv, sealed)
        }
    } catch (e: VaultIntegrityException) {
        throw e
    } catch (e: Exception) {
        throw VaultIntegrityException("Vault decryption failed (tampered ciphertext or wrong key).", e)
    }
}

data class ClientIdentityMaterial(
    val uniqueIdHex: String,
    val clientCertDerB64: String,
    val clientPrivateKeyPkcs8B64: String
) {
    fun decodeCertificate(): X509Certificate =
        SunshineCrypto.decodeX509CertificateDer(Base64.getDecoder().decode(clientCertDerB64))

    fun decodePrivateKey(): PrivateKey =
        SunshineCrypto.decodePkcs8PrivateKey(Base64.getDecoder().decode(clientPrivateKeyPkcs8B64))

    override fun toString(): String =
        "ClientIdentityMaterial(uniqueIdHex=$uniqueIdHex, clientCert=[REDACTED_B64], clientPrivateKey=[REDACTED_PKCS8])"
}

data class TrustedHostRecord(
    val hostId: String,
    val uniqueId: String,
    val displayName: String,
    val ipAddress: String,
    val httpPort: Int,
    val httpsPort: Int,
    val serverCertDerB64: String,
    val serverCertSha256: String,
    val pairedAtEpochSecs: Long,
    val lastSeenEpochSecs: Long,
    val revoked: Boolean = false
) {
    fun decodeServerCertificate(): X509Certificate =
        SunshineCrypto.decodeX509CertificateDer(Base64.getDecoder().decode(serverCertDerB64))

    override fun toString(): String =
        "TrustedHostRecord(hostId=$hostId, displayName=$displayName, ip=$ipAddress, revoked=$revoked, sha256=${serverCertSha256.take(12)}...)"
}

data class ClientPreferences(
    val quality: StreamQualityConfig = StreamQualityConfig(),
    val controllerDeadzone: Float = 0.08f,
    val allowPhoneVibrationFallback: Boolean = false
)

private data class VaultSnapshot(
    var identity: ClientIdentityMaterial? = null,
    val hosts: MutableMap<String, TrustedHostRecord> = linkedMapOf(),
    var preferences: ClientPreferences = ClientPreferences()
)

/**
 * Persistent encrypted storage for NexaDesk client TLS identity + paired Sunshine hosts.
 * Zero plaintext certificates, private keys, or credentials are written to disk.
 */
class PersistentKeystoreVault(
    private val vaultFile: File,
    private val cipher: SecretBoxCipher
) {
    private val lock = Any()
    private var snapshot: VaultSnapshot = loadOrInitLocked()

    private fun loadOrInitLocked(): VaultSnapshot {
        if (!vaultFile.exists()) {
            return VaultSnapshot()
        }
        val encrypted = vaultFile.readBytes()
        if (encrypted.isEmpty()) return VaultSnapshot()
        val plaintext = cipher.decrypt(encrypted)
        return deserializeSnapshot(plaintext.toString(Charsets.UTF_8))
    }

    private fun persistLocked() {
        val parent = vaultFile.parentFile
        if (parent != null && !parent.exists()) {
            parent.mkdirs()
        }
        val payload = serializeSnapshot(snapshot).toByteArray(Charsets.UTF_8)
        val encrypted = cipher.encrypt(payload)
        val tmp = File(vaultFile.parentFile, "${vaultFile.name}.tmp")
        tmp.writeBytes(encrypted)
        try {
            Files.move(
                tmp.toPath(),
                vaultFile.toPath(),
                StandardCopyOption.REPLACE_EXISTING,
                StandardCopyOption.ATOMIC_MOVE
            )
        } catch (_: AtomicMoveNotSupportedException) {
            Files.move(
                tmp.toPath(),
                vaultFile.toPath(),
                StandardCopyOption.REPLACE_EXISTING
            )
        }
    }

    fun getOrCreateClientIdentity(): ClientIdentityMaterial = synchronized(lock) {
        snapshot.identity?.let { return it }
        val generated = ClientCertificateBuilder.generateRsa2048SelfSigned("NexaDeskAndroid")
        val material = ClientIdentityMaterial(
            uniqueIdHex = SunshineCrypto.generateUniqueId16Hex(),
            clientCertDerB64 = Base64.getEncoder().encodeToString(generated.certificate.encoded),
            clientPrivateKeyPkcs8B64 = Base64.getEncoder().encodeToString(generated.keyPair.private.encoded)
        )
        snapshot.identity = material
        persistLocked()
        material
    }

    fun saveTrustedHost(record: TrustedHostRecord) = synchronized(lock) {
        snapshot.hosts[record.hostId] = record
        persistLocked()
    }

    fun getTrustedHost(hostId: String): TrustedHostRecord? = synchronized(lock) {
        snapshot.hosts[hostId]?.takeUnless { it.revoked }
    }

    fun findByIp(ipAddress: String): TrustedHostRecord? = synchronized(lock) {
        snapshot.hosts.values.firstOrNull { !it.revoked && it.ipAddress == ipAddress }
    }

    fun listTrustedHosts(): List<TrustedHostRecord> = synchronized(lock) {
        snapshot.hosts.values.filter { !it.revoked }.toList()
    }

    fun revokeAndRemoveHost(hostId: String): Boolean = synchronized(lock) {
        val removed = snapshot.hosts.remove(hostId) != null
        if (removed) {
            persistLocked()
        }
        removed
    }

    fun reloadFromDisk() = synchronized(lock) {
        snapshot = loadOrInitLocked()
    }

    fun getClientPreferences(): ClientPreferences = synchronized(lock) {
        snapshot.preferences
    }

    fun saveClientPreferences(preferences: ClientPreferences) = synchronized(lock) {
        snapshot.preferences = preferences.copy(
            controllerDeadzone = preferences.controllerDeadzone.coerceIn(0f, 0.35f)
        )
        persistLocked()
    }

    companion object {
        private fun b64Encode(s: String): String =
            Base64.getUrlEncoder().withoutPadding().encodeToString(s.toByteArray(Charsets.UTF_8))

        private fun b64Decode(s: String): String =
            String(Base64.getUrlDecoder().decode(s), Charsets.UTF_8)

        private fun serializeSnapshot(snap: VaultSnapshot): String {
            val sb = StringBuilder()
            snap.identity?.let { id ->
                sb.append("ID|")
                    .append(b64Encode(id.uniqueIdHex)).append('|')
                    .append(id.clientCertDerB64).append('|')
                    .append(id.clientPrivateKeyPkcs8B64).append('\n')
            }
            for (h in snap.hosts.values) {
                sb.append("HOST|")
                    .append(b64Encode(h.hostId)).append('|')
                    .append(b64Encode(h.uniqueId)).append('|')
                    .append(b64Encode(h.displayName)).append('|')
                    .append(b64Encode(h.ipAddress)).append('|')
                    .append(h.httpPort).append('|')
                    .append(h.httpsPort).append('|')
                    .append(h.serverCertDerB64).append('|')
                    .append(b64Encode(h.serverCertSha256)).append('|')
                    .append(h.pairedAtEpochSecs).append('|')
                    .append(h.lastSeenEpochSecs).append('|')
                    .append(h.revoked).append('\n')
            }
            val p = snap.preferences
            sb.append("PREF|")
                .append(b64Encode(p.quality.resolution)).append('|')
                .append(p.quality.fps).append('|')
                .append(p.quality.bitrateKbps).append('|')
                .append(b64Encode(p.quality.codec)).append('|')
                .append(p.quality.audioFxOn).append('|')
                .append(p.controllerDeadzone).append('|')
                .append(p.allowPhoneVibrationFallback).append('\n')
            return sb.toString()
        }

        private fun deserializeSnapshot(text: String): VaultSnapshot {
            val snap = VaultSnapshot()
            for (line in text.lineSequence()) {
                if (line.isBlank()) continue
                val parts = line.split('|')
                when (parts.firstOrNull()) {
                    "ID" -> if (parts.size >= 4) {
                        snap.identity = ClientIdentityMaterial(
                            uniqueIdHex = b64Decode(parts[1]),
                            clientCertDerB64 = parts[2],
                            clientPrivateKeyPkcs8B64 = parts[3]
                        )
                    }
                    "HOST" -> if (parts.size >= 12) {
                        val rec = TrustedHostRecord(
                            hostId = b64Decode(parts[1]),
                            uniqueId = b64Decode(parts[2]),
                            displayName = b64Decode(parts[3]),
                            ipAddress = b64Decode(parts[4]),
                            httpPort = parts[5].toInt(),
                            httpsPort = parts[6].toInt(),
                            serverCertDerB64 = parts[7],
                            serverCertSha256 = b64Decode(parts[8]),
                            pairedAtEpochSecs = parts[9].toLong(),
                            lastSeenEpochSecs = parts[10].toLong(),
                            revoked = parts[11].toBooleanStrictOrNull() ?: false
                        )
                        snap.hosts[rec.hostId] = rec
                    }
                    "PREF" -> if (parts.size >= 8) {
                        snap.preferences = ClientPreferences(
                            quality = StreamQualityConfig(
                                resolution = b64Decode(parts[1]),
                                fps = parts[2].toIntOrNull()?.coerceIn(30, 120) ?: 60,
                                bitrateKbps = parts[3].toIntOrNull()?.coerceIn(4000, 50000) ?: 8000,
                                codec = b64Decode(parts[4]),
                                audioFxOn = parts[5].toBooleanStrictOrNull() ?: true
                            ),
                            controllerDeadzone = parts[6].toFloatOrNull()?.coerceIn(0f, 0.35f) ?: 0.08f,
                            allowPhoneVibrationFallback = parts[7].toBooleanStrictOrNull() ?: false
                        )
                    }
                }
            }
            return snap
        }
    }
}
