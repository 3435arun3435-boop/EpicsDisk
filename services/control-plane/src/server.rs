use crate::config::TlsConfig;
use crate::error::{ControlPlaneError, ControlPlaneErrorCode};
use crate::routes::{build_router, ControlPlaneState};
use axum::body::Body;
use axum::extract::Request;
use hyper::server::conn::http1;
use hyper_util::rt::TokioIo;
use rustls::ServerConfig;
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer};
use std::net::SocketAddr;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;
use tower::Service;

pub struct RunningServerHandle {
    pub local_addr: SocketAddr,
    pub tls_enabled: bool,
    shutdown_tx: watch::Sender<bool>,
    task: JoinHandle<()>,
}

impl RunningServerHandle {
    pub async fn shutdown(self) {
        let _ = self.shutdown_tx.send(true);
        let _ = self.task.await;
    }
}

pub fn build_tls_acceptor(tls_cfg: &TlsConfig) -> Result<TlsAcceptor, ControlPlaneError> {
    let cert_bytes = std::fs::read(&tls_cfg.cert_pem_path).map_err(|e| {
        ControlPlaneError::new(
            ControlPlaneErrorCode::InvalidConfig,
            format!("Failed to read TLS certificate PEM: {e}"),
        )
    })?;
    let key_bytes = std::fs::read(&tls_cfg.key_pem_path).map_err(|e| {
        ControlPlaneError::new(
            ControlPlaneErrorCode::InvalidConfig,
            format!("Failed to read TLS private key PEM: {e}"),
        )
    })?;

    let certs: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(&cert_bytes)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::InvalidConfig,
                format!("Invalid TLS certificate PEM: {e}"),
            )
        })?;
    if certs.is_empty() {
        return Err(ControlPlaneError::new(
            ControlPlaneErrorCode::InvalidConfig,
            "No X.509 certificates found in TLS PEM file",
        ));
    }

    let key = PrivateKeyDer::from_pem_slice(&key_bytes).map_err(|e| {
        ControlPlaneError::new(
            ControlPlaneErrorCode::InvalidConfig,
            format!("Invalid TLS private key PEM: {e}"),
        )
    })?;

    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let server_cfg = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| ControlPlaneError::new(ControlPlaneErrorCode::InvalidConfig, e.to_string()))?
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|e| ControlPlaneError::new(ControlPlaneErrorCode::InvalidConfig, e.to_string()))?;

    Ok(TlsAcceptor::from(Arc::new(server_cfg)))
}

async fn serve_connection<IO>(io: IO, router: axum::Router)
where
    IO: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let service = hyper::service::service_fn(move |req: Request<hyper::body::Incoming>| {
        let mut r = router.clone();
        async move {
            let axum_req = req.map(Body::new);
            r.call(axum_req).await
        }
    });
    let _ = http1::Builder::new()
        .serve_connection(TokioIo::new(io), service)
        .await;
}

/// Starts the Axum Control Plane HTTP or TLS-1.2/1.3 listener cleanly with graceful shutdown.
pub async fn spawn_control_plane_server(
    state: Arc<ControlPlaneState>,
) -> Result<RunningServerHandle, ControlPlaneError> {
    let (bind_addr, tls_cfg) = {
        let cfg = state.config.lock().expect("cfg lock");
        cfg.validate()?;
        (cfg.bind_addr, cfg.tls.clone())
    };

    let acceptor = match tls_cfg.as_ref() {
        Some(t) => Some(build_tls_acceptor(t)?),
        None => None,
    };

    let listener = TcpListener::bind(bind_addr).await.map_err(|e| {
        ControlPlaneError::new(
            ControlPlaneErrorCode::InternalError,
            format!("Failed to bind control plane listener on {bind_addr}: {e}"),
        )
    })?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| ControlPlaneError::new(ControlPlaneErrorCode::InternalError, e.to_string()))?;

    let tls_enabled = acceptor.is_some();
    let router = build_router(state.clone());
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

    let task = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        state.ready.store(false, Ordering::SeqCst);
                        break;
                    }
                }
                accept_res = listener.accept() => {
                    let Ok((stream, _peer)) = accept_res else {
                        break;
                    };
                    let app = router.clone();
                    match &acceptor {
                        Some(tls) => {
                            let tls_cloned = tls.clone();
                            tokio::spawn(async move {
                                if let Ok(tls_stream) = tls_cloned.accept(stream).await {
                                    serve_connection(tls_stream, app).await;
                                }
                            });
                        }
                        None => {
                            tokio::spawn(async move {
                                serve_connection(stream, app).await;
                            });
                        }
                    }
                }
            }
        }
    });

    Ok(RunningServerHandle {
        local_addr,
        tls_enabled,
        shutdown_tx,
        task,
    })
}
