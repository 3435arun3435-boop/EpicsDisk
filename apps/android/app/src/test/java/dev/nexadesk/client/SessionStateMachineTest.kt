package dev.nexadesk.client

import dev.nexadesk.client.model.ClientSessionState
import dev.nexadesk.client.model.DeviceFormFactor
import dev.nexadesk.client.model.EngineMode
import dev.nexadesk.client.model.ModePrecedenceResolver
import dev.nexadesk.client.model.SessionEvent
import dev.nexadesk.client.model.SessionStateMachine
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SessionStateMachineTest {
    @Test
    fun enforcesValidLifecycleAndTearsDownInputsOnInterrupt() {
        val sm = SessionStateMachine()
        assertEquals(ClientSessionState.DISCONNECTED, sm.state)
        assertTrue(sm.apply(SessionEvent.RequestStartMode(EngineMode.GAMING)).isFailure)

        assertTrue(sm.apply(SessionEvent.BeginDiscovery).isSuccess)
        assertTrue(sm.apply(SessionEvent.HostConnected).isSuccess)
        assertTrue(sm.apply(SessionEvent.BeginAuthentication).isSuccess)
        assertTrue(sm.apply(SessionEvent.AuthenticatedReady).isSuccess)
        assertEquals(ClientSessionState.READY, sm.state)

        assertTrue(sm.apply(SessionEvent.RequestStartMode(EngineMode.GAMING)).isSuccess)
        assertTrue(sm.apply(SessionEvent.ModeStreamStarted(EngineMode.GAMING)).isSuccess)
        assertEquals(ClientSessionState.GAMING_ACTIVE, sm.state)
        assertTrue(sm.isStreamingInputAuthorized())

        // Cannot jump straight to Desktop while Gaming is active
        assertTrue(sm.apply(SessionEvent.RequestStartMode(EngineMode.DESKTOP)).isFailure)

        val interrupted = sm.apply(SessionEvent.ConnectionInterrupted("Wi-Fi dropped")).getOrThrow()
        assertEquals(ClientSessionState.RECONNECTING, interrupted.state)
        assertTrue(interrupted.teardownInputsRequired)
        assertTrue(interrupted.stopHapticsRequired)
        assertFalse(sm.isStreamingInputAuthorized())

        sm.apply(SessionEvent.ReconnectSucceeded(EngineMode.GAMING)).getOrThrow()
        assertEquals(ClientSessionState.GAMING_ACTIVE, sm.state)

        val stopped = sm.apply(SessionEvent.Disconnect).getOrThrow()
        assertEquals(ClientSessionState.DISCONNECTED, stopped.state)
        assertTrue(stopped.teardownInputsRequired)
    }

    @Test
    fun modePrecedenceRespectsManualOverrideOverDeviceDefault() {
        val phoneDefault = ModePrecedenceResolver.resolve(
            formFactor = DeviceFormFactor.PHONE,
            hasHardwareKeyboard = false,
            hasPointer = false,
            controllerConnected = false,
            activeSessionMode = null,
            savedPreference = null,
            manualOverride = null
        )
        assertEquals(EngineMode.GAMING, phoneDefault)

        val phoneManualDesktop = ModePrecedenceResolver.resolve(
            formFactor = DeviceFormFactor.PHONE,
            hasHardwareKeyboard = false,
            hasPointer = false,
            controllerConnected = true,
            activeSessionMode = EngineMode.GAMING,
            savedPreference = EngineMode.GAMING,
            manualOverride = EngineMode.DESKTOP
        )
        assertEquals(EngineMode.DESKTOP, phoneManualDesktop)
    }

    @Test
    fun endDiscoveryRestoresPreviousReadyOrDisconnectedStateAndErrorRecoversViaHostConnected() {
        val sm = SessionStateMachine()

        // Discovery from DISCONNECTED ends back at DISCONNECTED
        assertTrue(sm.apply(SessionEvent.BeginDiscovery).isSuccess)
        assertEquals(ClientSessionState.DISCOVERING, sm.state)
        assertTrue(sm.apply(SessionEvent.EndDiscovery(restoreReady = false)).isSuccess)
        assertEquals(ClientSessionState.DISCONNECTED, sm.state)

        // Pair/auth to READY, scan again, then EndDiscovery(restoreReady = true) returns to READY
        assertTrue(sm.apply(SessionEvent.HostConnected).isSuccess)
        assertTrue(sm.apply(SessionEvent.BeginAuthentication).isSuccess)
        assertTrue(sm.apply(SessionEvent.AuthenticatedReady).isSuccess)
        assertEquals(ClientSessionState.READY, sm.state)

        assertTrue(sm.apply(SessionEvent.BeginDiscovery).isSuccess)
        assertEquals(ClientSessionState.DISCOVERING, sm.state)
        assertTrue(sm.apply(SessionEvent.EndDiscovery(restoreReady = true)).isSuccess)
        assertEquals(ClientSessionState.READY, sm.state)

        // Error state can recover cleanly via HostConnected -> BeginAuthentication -> AuthenticatedReady
        val failOutcome = sm.apply(SessionEvent.Fail("Temporary PIN failure")).getOrThrow()
        assertEquals(ClientSessionState.ERROR, failOutcome.state)
        assertEquals("Temporary PIN failure", failOutcome.lastError)

        assertTrue(sm.apply(SessionEvent.HostConnected).isSuccess)
        assertTrue(sm.apply(SessionEvent.BeginAuthentication).isSuccess)
        val recovered = sm.apply(SessionEvent.AuthenticatedReady).getOrThrow()
        assertEquals(ClientSessionState.READY, recovered.state)
        assertEquals(null, recovered.lastError)
    }
}
