use crate::config::PROTOCOL_VERSION;
use crate::error::{ControlPlaneError, ControlPlaneErrorCode};
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use nexadesk_client_core::{constant_time_eq_bytes, sha256_hex, HostTransport};
use nexadesk_host_manager::{IpcCommand, IpcRequest, IpcResponse};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::{ClientConfig, DigitallySignedStruct, Error as TlsError, SignatureScheme};
use rustls_pki_types::{CertificateDer, ServerName, UnixTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlPlaneConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    Failed,
}

#[derive(Debug)]
struct PinnedFingerprintVerifier {
    expected_sha256_hex: String,
    provider: Arc<rustls::crypto::CryptoProvider>,
}

impl ServerCertVerifier for PinnedFingerprintVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, TlsError> {
        let actual_fp = sha256_hex(end_entity.as_ref());
        let expected = self.expected_sha256_hex.to_ascii_lowercase();
        if !constant_time_eq_bytes(actual_fp.as_bytes(), expected.as_bytes()) {
            return Err(TlsError::General(format!(
                "TLS server certificate fingerprint mismatch (expected {}..., got {}...)",
                &expected[..expected.len().min(12)],
                &actual_fp[..actual_fp.len().min(12)],
            )));
        }
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// Authenticated, certificate-fingerprint-pinned TLS client for the Phase 6 Control Plane.
pub struct ControlPlaneTlsClient {
    addr: SocketAddr,
    expected_cert_sha256: String,
    max_retries: u32,
    timeout_ms: u64,
    state: ControlPlaneConnectionState,
}

impl ControlPlaneTlsClient {
    pub fn new(
        addr: SocketAddr,
        expected_cert_sha256: String,
        max_retries: u32,
        timeout_ms: u64,
    ) -> Self {
        Self {
            addr,
            expected_cert_sha256,
            max_retries: max_retries.max(1),
            timeout_ms: timeout_ms.max(100),
            state: ControlPlaneConnectionState::Disconnected,
        }
    }

    pub fn state(&self) -> ControlPlaneConnectionState {
        self.state
    }

    pub async fn healthz(&mut self) -> Result<Value, ControlPlaneError> {
        self.get_json("/healthz", None).await
    }

    pub async fn get_json(
        &mut self,
        path: &str,
        bearer: Option<&str>,
    ) -> Result<Value, ControlPlaneError> {
        self.request_json(Method::GET, path, bearer, None).await
    }

    pub async fn post_json(
        &mut self,
        path: &str,
        bearer: Option<&str>,
        body: Option<Value>,
    ) -> Result<Value, ControlPlaneError> {
        self.request_json(Method::POST, path, bearer, body).await
    }

    pub async fn request_json(
        &mut self,
        method: Method,
        path: &str,
        bearer: Option<&str>,
        body: Option<Value>,
    ) -> Result<Value, ControlPlaneError> {
        self.state = if self.state == ControlPlaneConnectionState::Connected {
            ControlPlaneConnectionState::Reconnecting
        } else {
            ControlPlaneConnectionState::Connecting
        };

        let mut last_err = None;
        for attempt in 1..=self.max_retries {
            match tokio::time::timeout(
                Duration::from_millis(self.timeout_ms),
                self.send_once(method.clone(), path, bearer, body.clone()),
            )
            .await
            {
                Ok(Ok(val)) => {
                    self.state = ControlPlaneConnectionState::Connected;
                    return Ok(val);
                }
                Ok(Err(err)) => {
                    // Do not retry application-level 4xx/rate-limit/pin failures blindly
                    if matches!(
                        err.code,
                        ControlPlaneErrorCode::Unauthorized
                            | ControlPlaneErrorCode::Forbidden
                            | ControlPlaneErrorCode::RateLimited
                            | ControlPlaneErrorCode::BadRequest
                    ) || err.message.contains("fingerprint mismatch")
                    {
                        self.state = ControlPlaneConnectionState::Failed;
                        return Err(err);
                    }
                    last_err = Some(err);
                }
                Err(_) => {
                    last_err = Some(ControlPlaneError::new(
                        ControlPlaneErrorCode::Expired,
                        format!("TLS request timed out after {} ms", self.timeout_ms),
                    ));
                }
            }
            if attempt < self.max_retries {
                tokio::time::sleep(Duration::from_millis(25 * attempt as u64)).await;
            }
        }
        self.state = ControlPlaneConnectionState::Failed;
        Err(last_err.unwrap_or_else(|| {
            ControlPlaneError::new(ControlPlaneErrorCode::InternalError, "TLS request failed")
        }))
    }

    async fn send_once(
        &self,
        method: Method,
        path: &str,
        bearer: Option<&str>,
        body: Option<Value>,
    ) -> Result<Value, ControlPlaneError> {
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let verifier = Arc::new(PinnedFingerprintVerifier {
            expected_sha256_hex: self.expected_cert_sha256.clone(),
            provider: provider.clone(),
        });

        let client_cfg = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| {
                ControlPlaneError::new(ControlPlaneErrorCode::InternalError, e.to_string())
            })?
            .dangerous()
            .with_custom_certificate_verifier(verifier)
            .with_no_client_auth();

        let connector = TlsConnector::from(Arc::new(client_cfg));
        let tcp = TcpStream::connect(self.addr).await.map_err(|e| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::InternalError,
                format!("TCP connect error: {e}"),
            )
        })?;
        let server_name = ServerName::IpAddress(self.addr.ip().into());
        let tls_stream = connector.connect(server_name, tcp).await.map_err(|e| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::Unauthorized,
                format!("TLS handshake / certificate pin error: {e}"),
            )
        })?;

        let (mut sender, conn) = http1::handshake(TokioIo::new(tls_stream))
            .await
            .map_err(|e| {
                ControlPlaneError::new(ControlPlaneErrorCode::InternalError, e.to_string())
            })?;
        tokio::spawn(async move {
            let _ = conn.await;
        });

        let mut req_builder = Request::builder()
            .method(method)
            .uri(path)
            .header("host", self.addr.to_string())
            .header("x-nexadesk-protocol", PROTOCOL_VERSION);
        if let Some(tok) = bearer {
            req_builder = req_builder.header("authorization", format!("Bearer {tok}"));
        }
        let req = match body {
            Some(v) => req_builder
                .header("content-type", "application/json")
                .body(Body::from(v.to_string()))
                .map_err(|e| {
                    ControlPlaneError::new(ControlPlaneErrorCode::BadRequest, e.to_string())
                })?,
            None => req_builder.body(Body::empty()).map_err(|e| {
                ControlPlaneError::new(ControlPlaneErrorCode::BadRequest, e.to_string())
            })?,
        };

        let resp = sender.send_request(req).await.map_err(|e| {
            ControlPlaneError::new(
                ControlPlaneErrorCode::InternalError,
                format!("HTTP error: {e}"),
            )
        })?;

        let negotiated_proto = resp
            .headers()
            .get("x-nexadesk-protocol")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if negotiated_proto != PROTOCOL_VERSION {
            return Err(ControlPlaneError::new(
                ControlPlaneErrorCode::BadRequest,
                format!("Unsupported server protocol version '{negotiated_proto}'"),
            ));
        }

        let status = resp.status();
        let bytes = resp
            .into_body()
            .collect()
            .await
            .map_err(|e| {
                ControlPlaneError::new(ControlPlaneErrorCode::InternalError, e.to_string())
            })?
            .to_bytes();
        let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);

        if status.is_success() {
            Ok(parsed)
        } else {
            let code = match status {
                StatusCode::UNAUTHORIZED => ControlPlaneErrorCode::Unauthorized,
                StatusCode::FORBIDDEN => ControlPlaneErrorCode::Forbidden,
                StatusCode::TOO_MANY_REQUESTS => ControlPlaneErrorCode::RateLimited,
                StatusCode::GONE => ControlPlaneErrorCode::Expired,
                StatusCode::CONFLICT => ControlPlaneErrorCode::Conflict,
                StatusCode::PAYLOAD_TOO_LARGE => ControlPlaneErrorCode::PayloadTooLarge,
                _ => ControlPlaneErrorCode::BadRequest,
            };
            let msg = parsed
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("Control plane request rejected")
                .to_string();
            Err(ControlPlaneError::new(code, msg))
        }
    }
}

/// Mediated local Host Manager IPC connector keeping engine control separate from streaming frames.
pub struct LocalHostIpcRelay<T: HostTransport> {
    transport: T,
}

impl<T: HostTransport> LocalHostIpcRelay<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    pub fn is_simulated(&self) -> bool {
        self.transport.is_simulated()
    }

    pub fn query_host_status(
        &mut self,
        request_id: &str,
    ) -> Result<IpcResponse, ControlPlaneError> {
        self.transport
            .send(IpcRequest {
                protocol_version: PROTOCOL_VERSION.to_string(),
                request_id: request_id.to_string(),
                action: IpcCommand::GetHostStatus,
            })
            .map_err(|e| ControlPlaneError::new(ControlPlaneErrorCode::InternalError, e.message))
    }
}
