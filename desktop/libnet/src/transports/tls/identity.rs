use std::{fs, path::Path};

use sha2::{Digest, Sha256};
use tokio_rustls::rustls::pki_types::CertificateDer;
use tokio_rustls::rustls::pki_types::pem::PemObject;

use crate::transports::tls::TlsError;

pub type Fingerprint = [u8; 32];

pub fn fingerprint(cert: &CertificateDer<'_>) -> Fingerprint {
    Sha256::digest(cert.as_ref()).into()
}

pub fn peer_fingerprint(certs: Option<&[CertificateDer<'_>]>) -> Option<Fingerprint> {
    certs?.first().map(fingerprint)
}

pub fn to_hex(fp: &Fingerprint) -> String {
    fp.iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

pub fn short(fp: &Fingerprint) -> String {
    fp.iter()
        .take(8)
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

pub fn from_hex(s: &str) -> anyhow::Result<Fingerprint> {
    let bytes: Vec<u8> = s
        .split(":")
        .map(|p| u8::from_str_radix(p, 16))
        .collect::<Result<_, _>>()?;
    bytes
        .try_into()
        .map_err(|_| anyhow::anyhow!("fingerprint should be 32 byte"))
}

/// if cert with key not yet generated, give fingerpint cert
pub fn ensure_identity(
    cert_path: &Path,
    key_path: &Path,
    name: &str,
) -> Result<Fingerprint, TlsError> {
    if !cert_path.exists() || !key_path.exists() {
        let rcgen::CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(vec![name.to_string()])?;

        if let Some(dir) = key_path.parent() {
            fs::create_dir_all(dir)?;
        }

        fs::write(cert_path, cert.pem())?;
        fs::write(key_path, signing_key.serialize_pem())?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(key_path, fs::Permissions::from_mode(0o600))?;
        }
    }

    let cert = CertificateDer::from_pem_file(cert_path)?;
    Ok(fingerprint(&cert))
}
