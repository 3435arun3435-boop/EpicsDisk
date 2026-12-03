use nexadesk_control_plane::config::ControlPlaneConfig;
use nexadesk_control_plane::routes::ControlPlaneState;
use nexadesk_control_plane::server::spawn_control_plane_server;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (config, generated_admin) = ControlPlaneConfig::from_env()?;
    let state = Arc::new(ControlPlaneState::initialize(config)?);

    if let Some(_ephemeral_token) = generated_admin {
        // Never print raw admin token to logs; operator sets NEXADESK_CONTROL_PLANE_ADMIN_TOKEN explicitly.
        tracing::info!(
            "NexaDesk Control Plane generated an ephemeral per-run admin token hash; set NEXADESK_CONTROL_PLANE_ADMIN_TOKEN for persistent operator auth."
        );
    }

    let handle = spawn_control_plane_server(state).await?;
    tracing::info!(
        "NexaDesk Control Plane listening on {} (tls={})",
        handle.local_addr,
        handle.tls_enabled
    );
    let _ = tokio::signal::ctrl_c().await;
    handle.shutdown().await;
    Ok(())
}
