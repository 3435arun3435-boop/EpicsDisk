package dev.nexadesk.client

import dev.nexadesk.client.discovery.HostAddressValidation
import dev.nexadesk.client.discovery.HostAddressValidator
import dev.nexadesk.client.security.InMemoryCredentialStorage
import dev.nexadesk.client.security.PairingAuthManager
import dev.nexadesk.client.security.PairingChallenge
import dev.nexadesk.client.security.PairingResult
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PairingAndDiscoveryTest {
    @Test
    fun discoveryRejectsWildcardLoopbackAndUnapprovedPublic() {
        assertTrue(HostAddressValidator.validate("0.0.0.0") is HostAddressValidation.Invalid)
        assertTrue(HostAddressValidator.validate("127.0.0.1") is HostAddressValidation.Invalid)
        assertTrue(HostAddressValidator.validate("8.8.8.8") is HostAddressValidation.Invalid)

        val lan = HostAddressValidator.validate("10.227.248.12")
        assertTrue(lan is HostAddressValidation.Valid && !lan.isTrustedVpnCgnat)

        val tailscale = HostAddressValidator.validate("100.64.0.22")
        assertTrue(tailscale is HostAddressValidation.Valid && tailscale.isTrustedVpnCgnat)
    }

    @Test
    fun pairingChallengeEnforcesExpiryReplayProtectionAndUnpair() {
        val store = InMemoryCredentialStorage()
        val fp = PairingAuthManager.sha256Hex("win-host-cert".toByteArray())
        val chg = PairingChallenge(
            challengeId = "ch-1",
            hostId = "desktop-1",
            hostFingerprintSha256 = fp,
            nonceHex = "abcd1234",
            issuedAtEpochSecs = 100L,
            expiresAtEpochSecs = 220L
        )
        val proof = PairingAuthManager.computeProof("739201", chg, "moto-g34")

        val expired = PairingAuthManager.verifyChallengeAndPair(
            challenge = chg.copy(),
            expectedPin = "739201",
            expectedHostFingerprint = fp,
            deviceId = "moto-g34",
            displayName = "DESKTOP",
            presentedProofHex = proof,
            issuedSessionTokenSecret = "tok-xyz",
            nowEpochSecs = 221L,
            store = store
        )
        assertTrue(expired is PairingResult.Rejected)

        val paired = PairingAuthManager.verifyChallengeAndPair(
            challenge = chg,
            expectedPin = "739201",
            expectedHostFingerprint = fp,
            deviceId = "moto-g34",
            displayName = "DESKTOP",
            presentedProofHex = proof,
            issuedSessionTokenSecret = "tok-xyz",
            nowEpochSecs = 150L,
            store = store
        )
        assertTrue(paired is PairingResult.Paired)
        assertFalse(store.get("desktop-1")!!.revoked)

        // Replay of consumed challenge must fail.
        val replay = PairingAuthManager.verifyChallengeAndPair(
            challenge = chg,
            expectedPin = "739201",
            expectedHostFingerprint = fp,
            deviceId = "moto-g34",
            displayName = "DESKTOP",
            presentedProofHex = proof,
            issuedSessionTokenSecret = "tok-xyz",
            nowEpochSecs = 151L,
            store = store
        )
        assertTrue(replay is PairingResult.Rejected)

        PairingAuthManager.unpair("desktop-1", store)
        assertNull(store.get("desktop-1"))
    }
}
