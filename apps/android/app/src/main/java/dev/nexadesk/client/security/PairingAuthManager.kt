package dev.nexadesk.client.security

import java.security.MessageDigest
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec

data class PairingChallenge(
    val challengeId: String,
    val hostId: String,
    val hostFingerprintSha256: String,
    val nonceHex: String,
    val issuedAtEpochSecs: Long,
    val expiresAtEpochSecs: Long,
    var consumed: Boolean = false
)

data class PairedHostCredential(
    val hostId: String,
    val displayName: String,
    val hostFingerprintSha256: String,
    val deviceId: String,
    val tokenHashSha256Hex: String,
    val pairedAtEpochSecs: Long,
    val revoked: Boolean = false
)

interface CredentialStorage {
    fun save(credential: PairedHostCredential)
    fun get(hostId: String): PairedHostCredential?
    fun revoke(hostId: String): Boolean
    fun remove(hostId: String)
}

@Deprecated(
    message = "Non-persistent test store only. Use PersistentKeystoreVault backed by AndroidKeyStoreAesGcmCipher in production.",
    replaceWith = ReplaceWith("PersistentKeystoreVault")
)
class InMemoryCredentialStorage : CredentialStorage {
    private val map = linkedMapOf<String, PairedHostCredential>()
    override fun save(credential: PairedHostCredential) {
        map[credential.hostId] = credential
    }

    override fun get(hostId: String): PairedHostCredential? = map[hostId]

    override fun revoke(hostId: String): Boolean {
        val prev = map[hostId] ?: return false
        map[hostId] = prev.copy(revoked = true)
        return true
    }

    override fun remove(hostId: String) {
        map.remove(hostId)
    }
}

sealed class PairingResult {
    data class Paired(val credential: PairedHostCredential) : PairingResult()
    data class Rejected(val reason: String) : PairingResult()
}

/**
 * Standard JCA HMAC-SHA256 challenge pairing aligned with `crates/client-core/src/pairing.rs`.
 * Retained for deterministic unit-test challenge proof verification alongside `PersistentKeystoreVault`.
 */
object PairingAuthManager {
    fun sha256Hex(bytes: ByteArray): String {
        val digest = MessageDigest.getInstance("SHA-256").digest(bytes)
        return digest.joinToString("") { "%02x".format(it) }
    }

    fun computeProof(pin: String, challenge: PairingChallenge, deviceId: String): String {
        val payload = "${challenge.challengeId}|${challenge.nonceHex}|$deviceId|${challenge.hostFingerprintSha256}"
        val mac = Mac.getInstance("HmacSHA256")
        mac.init(SecretKeySpec(pin.trim().toByteArray(Charsets.UTF_8), "HmacSHA256"))
        val raw = mac.doFinal(payload.toByteArray(Charsets.UTF_8))
        return raw.joinToString("") { "%02x".format(it) }
    }

    fun verifyChallengeAndPair(
        challenge: PairingChallenge,
        expectedPin: String,
        expectedHostFingerprint: String,
        deviceId: String,
        displayName: String,
        presentedProofHex: String,
        issuedSessionTokenSecret: String,
        nowEpochSecs: Long,
        store: CredentialStorage
    ): PairingResult {
        if (deviceId.isBlank()) return PairingResult.Rejected("Missing client device identity.")
        if (challenge.consumed) return PairingResult.Rejected("Pairing challenge already used.")
        if (nowEpochSecs > challenge.expiresAtEpochSecs) {
            return PairingResult.Rejected("Pairing challenge expired; start a fresh code.")
        }
        val fpMatch = MessageDigest.isEqual(
            challenge.hostFingerprintSha256.toByteArray(Charsets.UTF_8),
            expectedHostFingerprint.toByteArray(Charsets.UTF_8)
        )
        if (!fpMatch) return PairingResult.Rejected("Host SHA-256 identity fingerprint mismatch.")

        val expectedProof = computeProof(expectedPin, challenge, deviceId)
        val proofValid = MessageDigest.isEqual(
            expectedProof.toByteArray(Charsets.UTF_8),
            presentedProofHex.trim().toByteArray(Charsets.UTF_8)
        )
        if (!proofValid) return PairingResult.Rejected("Invalid pairing PIN / challenge proof.")

        challenge.consumed = true
        val credential = PairedHostCredential(
            hostId = challenge.hostId,
            displayName = displayName,
            hostFingerprintSha256 = challenge.hostFingerprintSha256,
            deviceId = deviceId,
            tokenHashSha256Hex = sha256Hex(issuedSessionTokenSecret.toByteArray(Charsets.UTF_8)),
            pairedAtEpochSecs = nowEpochSecs,
            revoked = false
        )
        store.save(credential)
        return PairingResult.Paired(credential)
    }

    fun unpair(hostId: String, store: CredentialStorage) {
        store.revoke(hostId)
        store.remove(hostId)
    }
}
