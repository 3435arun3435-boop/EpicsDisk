package dev.nexadesk.client.model

sealed class SessionEvent {
    data object BeginDiscovery : SessionEvent()
    data class EndDiscovery(val restoreReady: Boolean) : SessionEvent()
    data object BeginPairing : SessionEvent()
    data object HostConnected : SessionEvent()
    data object BeginAuthentication : SessionEvent()
    data object AuthenticatedReady : SessionEvent()
    data class RequestStartMode(val mode: EngineMode) : SessionEvent()
    data class ModeStreamStarted(val mode: EngineMode) : SessionEvent()
    data class ConnectionInterrupted(val reason: String) : SessionEvent()
    data class ReconnectSucceeded(val restoredMode: EngineMode?) : SessionEvent()
    data object RequestStopMode : SessionEvent()
    data object ModeStopped : SessionEvent()
    data object ExplicitCancel : SessionEvent()
    data class Fail(val message: String) : SessionEvent()
    data object Disconnect : SessionEvent()
}

data class TransitionOutcome(
    val state: ClientSessionState,
    val activeMode: EngineMode?,
    val teardownInputsRequired: Boolean,
    val stopHapticsRequired: Boolean,
    val lastError: String?
)

/**
 * Mirrors `crates/client-core/src/session.rs` cleanly: prevents contradictory transitions
 * and guarantees input + haptics teardown on interruption, cancel, backgrounding, or disconnect.
 */
class SessionStateMachine {
    var state: ClientSessionState = ClientSessionState.DISCONNECTED
        private set
    var activeMode: EngineMode? = null
        private set
    var lastError: String? = null
        private set

    fun isStreamingInputAuthorized(): Boolean =
        state == ClientSessionState.DESKTOP_ACTIVE || state == ClientSessionState.GAMING_ACTIVE

    fun apply(event: SessionEvent): Result<TransitionOutcome> {
        var teardownInputs = false
        var stopHaptics = false

        when (event) {
            SessionEvent.BeginDiscovery -> {
                if (state !in setOf(
                        ClientSessionState.DISCONNECTED,
                        ClientSessionState.DISCOVERING,
                        ClientSessionState.CONNECTED,
                        ClientSessionState.ERROR,
                        ClientSessionState.READY
                    )
                ) {
                    return Result.failure(IllegalStateException("Cannot discover from $state"))
                }
                state = ClientSessionState.DISCOVERING
                lastError = null
            }

            is SessionEvent.EndDiscovery -> {
                if (state != ClientSessionState.DISCOVERING) {
                    return Result.failure(IllegalStateException("Cannot end discovery from $state"))
                }
                state = if (event.restoreReady) ClientSessionState.READY else ClientSessionState.DISCONNECTED
                lastError = null
            }

            SessionEvent.BeginPairing -> {
                if (state !in setOf(
                        ClientSessionState.DISCONNECTED,
                        ClientSessionState.DISCOVERING,
                        ClientSessionState.CONNECTED,
                        ClientSessionState.READY,
                        ClientSessionState.ERROR
                    )
                ) {
                    return Result.failure(IllegalStateException("Cannot pair from $state"))
                }
                state = ClientSessionState.PAIRING
                lastError = null
            }

            SessionEvent.HostConnected -> {
                if (state !in setOf(
                        ClientSessionState.DISCONNECTED,
                        ClientSessionState.DISCOVERING,
                        ClientSessionState.PAIRING,
                        ClientSessionState.RECONNECTING,
                        ClientSessionState.ERROR          // allow recovery from ERROR
                    )
                ) {
                    return Result.failure(IllegalStateException("Unexpected connect from $state"))
                }
                state = ClientSessionState.CONNECTED
                lastError = null
            }

            SessionEvent.BeginAuthentication -> {
                if (state !in setOf(ClientSessionState.CONNECTED, ClientSessionState.PAIRING)) {
                    return Result.failure(IllegalStateException("Cannot auth from $state"))
                }
                state = ClientSessionState.AUTHENTICATING
            }

            SessionEvent.AuthenticatedReady -> {
                if (state !in setOf(ClientSessionState.AUTHENTICATING, ClientSessionState.CONNECTED, ClientSessionState.STOPPING)) {
                    return Result.failure(IllegalStateException("Cannot mark READY from $state"))
                }
                state = ClientSessionState.READY
                activeMode = null
                lastError = null
            }

            is SessionEvent.RequestStartMode -> {
                if (state != ClientSessionState.READY) {
                    return Result.failure(IllegalStateException("Cannot start ${event.mode} while in $state"))
                }
                state = if (event.mode == EngineMode.DESKTOP) {
                    ClientSessionState.STARTING_DESKTOP
                } else {
                    ClientSessionState.STARTING_GAMING
                }
            }

            is SessionEvent.ModeStreamStarted -> {
                val valid = (state == ClientSessionState.STARTING_DESKTOP && event.mode == EngineMode.DESKTOP) ||
                    (state == ClientSessionState.STARTING_GAMING && event.mode == EngineMode.GAMING)
                if (!valid) {
                    return Result.failure(IllegalStateException("Cannot enter ${event.mode} active from $state"))
                }
                activeMode = event.mode
                state = if (event.mode == EngineMode.DESKTOP) {
                    ClientSessionState.DESKTOP_ACTIVE
                } else {
                    ClientSessionState.GAMING_ACTIVE
                }
            }

            is SessionEvent.ConnectionInterrupted -> {
                teardownInputs = true
                stopHaptics = true
                lastError = event.reason
                state = if (state in setOf(
                        ClientSessionState.DESKTOP_ACTIVE,
                        ClientSessionState.GAMING_ACTIVE,
                        ClientSessionState.STARTING_DESKTOP,
                        ClientSessionState.STARTING_GAMING,
                        ClientSessionState.READY,
                        ClientSessionState.CONNECTED,
                        ClientSessionState.RECONNECTING
                    )
                ) {
                    ClientSessionState.RECONNECTING
                } else {
                    ClientSessionState.ERROR
                }
            }

            is SessionEvent.ReconnectSucceeded -> {
                if (state != ClientSessionState.RECONNECTING) {
                    return Result.failure(IllegalStateException("Reconnect invalid from $state"))
                }
                lastError = null
                activeMode = event.restoredMode
                state = when (event.restoredMode) {
                    EngineMode.DESKTOP -> ClientSessionState.DESKTOP_ACTIVE
                    EngineMode.GAMING -> ClientSessionState.GAMING_ACTIVE
                    null -> ClientSessionState.READY
                }
            }

            SessionEvent.RequestStopMode -> {
                teardownInputs = true
                stopHaptics = true
                if (state !in setOf(
                        ClientSessionState.DESKTOP_ACTIVE,
                        ClientSessionState.GAMING_ACTIVE,
                        ClientSessionState.STARTING_DESKTOP,
                        ClientSessionState.STARTING_GAMING,
                        ClientSessionState.RECONNECTING
                    )
                ) {
                    return Result.failure(IllegalStateException("No mode running in $state"))
                }
                state = ClientSessionState.STOPPING
            }

            SessionEvent.ModeStopped, SessionEvent.ExplicitCancel -> {
                teardownInputs = true
                stopHaptics = true
                activeMode = null
                state = if (state in setOf(
                        ClientSessionState.DISCONNECTED,
                        ClientSessionState.DISCOVERING,
                        ClientSessionState.PAIRING
                    )
                ) {
                    ClientSessionState.DISCONNECTED
                } else {
                    ClientSessionState.READY
                }
            }

            is SessionEvent.Fail -> {
                teardownInputs = true
                stopHaptics = true
                activeMode = null
                lastError = event.message
                state = ClientSessionState.ERROR
            }

            SessionEvent.Disconnect -> {
                teardownInputs = true
                stopHaptics = true
                activeMode = null
                lastError = null
                state = ClientSessionState.DISCONNECTED
            }
        }

        return Result.success(
            TransitionOutcome(
                state = state,
                activeMode = activeMode,
                teardownInputsRequired = teardownInputs,
                stopHapticsRequired = stopHaptics,
                lastError = lastError
            )
        )
    }
}
