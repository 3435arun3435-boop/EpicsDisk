//! Coherent client-side session state machine (`Phase 4.4`) preventing contradictory states
//! and enforcing clean input/audio teardown on cancellation, backgrounding, or disconnect.

use nexadesk_host_manager::EngineMode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClientSessionState {
    Disconnected,
    Discovering,
    Pairing,
    Connected,
    Authenticating,
    Ready,
    StartingDesktop,
    DesktopActive,
    StartingGaming,
    GamingActive,
    Reconnecting,
    Stopping,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionEvent {
    BeginDiscovery,
    BeginPairing,
    HostConnected,
    BeginAuthentication,
    AuthenticatedReady,
    RequestStartMode(EngineMode),
    ModeStreamStarted(EngineMode),
    ConnectionInterrupted(String),
    ReconnectSucceeded(Option<EngineMode>),
    RequestStopMode,
    ModeStopped,
    ExplicitCancel,
    Fail(String),
    Disconnect,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransitionOutcome {
    pub state: ClientSessionState,
    pub active_mode: Option<EngineMode>,
    pub teardown_inputs_required: bool,
    pub stop_haptics_required: bool,
    pub last_error: Option<String>,
}

/// Validates and executes legal client session transitions cleanly.
#[derive(Debug, Clone)]
pub struct ClientSessionStateMachine {
    pub state: ClientSessionState,
    pub active_mode: Option<EngineMode>,
    pub authenticated_host_id: Option<String>,
    pub last_error: Option<String>,
}

impl Default for ClientSessionStateMachine {
    fn default() -> Self {
        Self {
            state: ClientSessionState::Disconnected,
            active_mode: None,
            authenticated_host_id: None,
            last_error: None,
        }
    }
}

impl ClientSessionStateMachine {
    pub fn apply(&mut self, event: SessionEvent) -> Result<TransitionOutcome, String> {
        let mut teardown_inputs_required = false;
        let mut stop_haptics_required = false;

        match event {
            SessionEvent::BeginDiscovery => match self.state {
                ClientSessionState::Disconnected
                | ClientSessionState::Error
                | ClientSessionState::Ready => {
                    self.state = ClientSessionState::Discovering;
                    self.last_error = None;
                }
                _ => {
                    return Err(format!(
                        "Cannot start discovery from active state {:?}",
                        self.state
                    ));
                }
            },
            SessionEvent::BeginPairing => match self.state {
                ClientSessionState::Disconnected
                | ClientSessionState::Discovering
                | ClientSessionState::Connected => {
                    self.state = ClientSessionState::Pairing;
                    self.last_error = None;
                }
                _ => return Err(format!("Cannot begin pairing from state {:?}", self.state)),
            },
            SessionEvent::HostConnected => match self.state {
                ClientSessionState::Disconnected
                | ClientSessionState::Discovering
                | ClientSessionState::Pairing
                | ClientSessionState::Reconnecting => {
                    self.state = ClientSessionState::Connected;
                    self.last_error = None;
                }
                _ => {
                    return Err(format!(
                        "Unexpected HostConnected transition from {:?}",
                        self.state
                    ));
                }
            },
            SessionEvent::BeginAuthentication => match self.state {
                ClientSessionState::Connected | ClientSessionState::Pairing => {
                    self.state = ClientSessionState::Authenticating;
                }
                _ => {
                    return Err(format!("Cannot authenticate from state {:?}", self.state));
                }
            },
            SessionEvent::AuthenticatedReady => match self.state {
                ClientSessionState::Authenticating
                | ClientSessionState::Connected
                | ClientSessionState::Stopping => {
                    self.state = ClientSessionState::Ready;
                    self.active_mode = None;
                    self.last_error = None;
                }
                _ => {
                    return Err(format!(
                        "Cannot enter Ready from unauthenticated state {:?}",
                        self.state
                    ));
                }
            },
            SessionEvent::RequestStartMode(mode) => {
                if self.state != ClientSessionState::Ready {
                    return Err(format!(
                        "Cannot start {:?} mode unless Ready (current: {:?})",
                        mode, self.state
                    ));
                }
                self.state = match mode {
                    EngineMode::Desktop => ClientSessionState::StartingDesktop,
                    EngineMode::Gaming => ClientSessionState::StartingGaming,
                };
            }
            SessionEvent::ModeStreamStarted(mode) => {
                let valid = matches!(
                    (self.state, mode),
                    (ClientSessionState::StartingDesktop, EngineMode::Desktop)
                        | (ClientSessionState::StartingGaming, EngineMode::Gaming)
                );
                if !valid {
                    return Err(format!(
                        "ModeStreamStarted({mode:?}) invalid in state {:?}",
                        self.state
                    ));
                }
                self.active_mode = Some(mode);
                self.state = match mode {
                    EngineMode::Desktop => ClientSessionState::DesktopActive,
                    EngineMode::Gaming => ClientSessionState::GamingActive,
                };
            }
            SessionEvent::ConnectionInterrupted(reason) => {
                teardown_inputs_required = true;
                stop_haptics_required = true;
                self.last_error = Some(reason);
                match self.state {
                    ClientSessionState::DesktopActive
                    | ClientSessionState::GamingActive
                    | ClientSessionState::StartingDesktop
                    | ClientSessionState::StartingGaming
                    | ClientSessionState::Ready
                    | ClientSessionState::Connected => {
                        self.state = ClientSessionState::Reconnecting;
                    }
                    _ => self.state = ClientSessionState::Error,
                }
            }
            SessionEvent::ReconnectSucceeded(restored_mode) => {
                if self.state != ClientSessionState::Reconnecting {
                    return Err(format!(
                        "ReconnectSucceeded invalid from state {:?}",
                        self.state
                    ));
                }
                self.last_error = None;
                self.active_mode = restored_mode;
                self.state = match restored_mode {
                    Some(EngineMode::Desktop) => ClientSessionState::DesktopActive,
                    Some(EngineMode::Gaming) => ClientSessionState::GamingActive,
                    None => ClientSessionState::Ready,
                };
            }
            SessionEvent::RequestStopMode => {
                teardown_inputs_required = true;
                stop_haptics_required = true;
                match self.state {
                    ClientSessionState::DesktopActive
                    | ClientSessionState::GamingActive
                    | ClientSessionState::StartingDesktop
                    | ClientSessionState::StartingGaming
                    | ClientSessionState::Reconnecting => {
                        self.state = ClientSessionState::Stopping;
                    }
                    _ => {
                        return Err(format!("No active mode to stop in state {:?}", self.state));
                    }
                }
            }
            SessionEvent::ModeStopped | SessionEvent::ExplicitCancel => {
                teardown_inputs_required = true;
                stop_haptics_required = true;
                self.active_mode = None;
                self.state = match self.state {
                    ClientSessionState::Disconnected
                    | ClientSessionState::Discovering
                    | ClientSessionState::Pairing => ClientSessionState::Disconnected,
                    _ => ClientSessionState::Ready,
                };
            }
            SessionEvent::Fail(msg) => {
                teardown_inputs_required = true;
                stop_haptics_required = true;
                self.active_mode = None;
                self.last_error = Some(msg);
                self.state = ClientSessionState::Error;
            }
            SessionEvent::Disconnect => {
                teardown_inputs_required = true;
                stop_haptics_required = true;
                self.active_mode = None;
                self.authenticated_host_id = None;
                self.state = ClientSessionState::Disconnected;
            }
        }

        Ok(TransitionOutcome {
            state: self.state,
            active_mode: self.active_mode,
            teardown_inputs_required,
            stop_haptics_required,
            last_error: self.last_error.clone(),
        })
    }

    pub fn is_streaming_input_authorized(&self) -> bool {
        matches!(
            self.state,
            ClientSessionState::DesktopActive | ClientSessionState::GamingActive
        )
    }
}
