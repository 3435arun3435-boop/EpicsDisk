//! NexaDesk Phase 4 shared client core library (`nexadesk-client-core`).

pub mod bridge;
pub mod connectivity;
pub mod device;
pub mod discovery;
pub mod pairing;
pub mod session;
pub mod wan;

pub use bridge::{
    AuthenticatedHostClient, HostTransport, LocalPipeHostTransport, MockHostTransport,
    TransportConfig, TransportConnectionState,
};
pub use device::{resolve_client_mode, ClientDeviceClass, ModeSelectionInput, PreferredModeStore};
pub use discovery::{
    is_private_lan_or_trusted_cgnat, validate_target_ipv4, DiscoveredHost, DiscoveryError,
    DiscoverySource,
};
pub use pairing::{
    compute_pairing_proof, constant_time_eq_bytes, hmac_sha256_hex, sha256_hex,
    verify_pairing_response, CredentialStore, DeviceIdentity, PairedCredential, PairingChallenge,
    PairingError,
};
pub use session::{ClientSessionState, ClientSessionStateMachine, SessionEvent, TransitionOutcome};
pub use wan::{
    authorize_wan_session, evaluate_wan_stream_health, validate_wan_overlay_ip,
    TailscaleOverlayProvider, TunnelConnectOutcome, WanError, WanTunnelProvider,
};
