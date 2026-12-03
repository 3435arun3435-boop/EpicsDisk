use nexadesk_control_plane::config::ControlPlaneConfig;
use nexadesk_control_plane::routes::{build_router, ControlPlaneState};
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (config, generated_admin) = ControlPlaneConfig::from_env()?;
    let bind_addr = config.bind_addr;
    let state = Arc::new(ControlPlaneState::initialize(config)?);
    let app = build_router(state.clone());

    if let Some(_ephemeral_token) = generated_admin {
        // Never print raw admin token to logs; operator sets NEXADESK_CONTROL_PLANE_ADMIN_TOKEN explicitly.
        tracing::info!(
            "NexaDesk Control Plane generated an ephemeral per-run admin token hash; set NEXADESK_CONTROL_PLANE_ADMIN_TOKEN for persistent operator auth."
        );
    }

    let listener = TcpListener::bind(bind_addr).await?;
    tracing::info!(
        "NexaDesk Control Plane listening on {}",
        listener.local_addr()?
    );
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = tokio::signal::ctrl_c().await;
            state
                .ready
                .store(false, std::sync::atomic::Ordering::SeqCst);
        })
        .await?;
    Ok(())
}
