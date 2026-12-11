use tokio_rustls::rustls::{self, pki_types::pem, server::VerifierBuilderError};

pub mod allowlist;
pub mod identity;
pub mod tls;
pub mod verifier;

#[derive(Debug, thiserror::Error)]
pub enum TlsError {
    #[error("failed to read/parse PEM file: {0}")]
    Pem(#[from] pem::Error),

    #[error("rustls configuration error: {0}")]
    Rustls(#[from] rustls::Error),

    #[error("client verifier error: {0}")]
    Verifier(#[from] VerifierBuilderError),

    #[error("failed to generate identity: {0}")]
    Generate(#[from] rcgen::Error),

    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),

    #[error("fingerprint must be 32 colon-separated hex bytes")]
    InvalidFingerprint,
}
