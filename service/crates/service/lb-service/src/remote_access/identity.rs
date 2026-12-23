//! The token and the certificate of remote access, made once per installation and kept in the protected secrets.

use std::io;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use lb_diag::Secret;
use lb_server::network::tls::TlsIdentity;
use lb_store::secrets::SecretStore;

const TOKEN: &str = "remote_access";
const CERTIFICATE: &str = "remote_access_certificate";

/// The token; made when there is none.
pub(super) fn token(secrets: &SecretStore) -> io::Result<Secret<String>> {
    match secrets.token(TOKEN).map_err(io::Error::other)? {
        Some(token) => Ok(token),
        None => make_token(secrets),
    }
}

/// Another token (256 random bits), stored in place of the old one.
pub(super) fn make_token(secrets: &SecretStore) -> io::Result<Secret<String>> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| io::Error::other(e.to_string()))?;
    let token = Secret::new(URL_SAFE_NO_PAD.encode(bytes));
    secrets.set_token(TOKEN, &token).map_err(io::Error::other)?;
    Ok(token)
}

/// The certificate with its key; made when there is none, or none that works.
pub(super) fn certificate(secrets: &SecretStore) -> io::Result<TlsIdentity> {
    let stored = secrets.token(CERTIFICATE).map_err(io::Error::other)?;
    if let Some(identity) = stored.and_then(|text| parse(text.expose()))
        && identity.usable()
    {
        return Ok(identity);
    }
    let identity = TlsIdentity::generate()?;
    let certificate = URL_SAFE_NO_PAD.encode(&identity.certificate);
    let key = URL_SAFE_NO_PAD.encode(&identity.key);
    let text = Secret::new(format!("{certificate}.{key}"));
    secrets
        .set_token(CERTIFICATE, &text)
        .map_err(io::Error::other)?;
    Ok(identity)
}

fn parse(text: &str) -> Option<TlsIdentity> {
    let (certificate, key) = text.split_once('.')?;
    Some(TlsIdentity {
        certificate: URL_SAFE_NO_PAD.decode(certificate).ok()?,
        key: URL_SAFE_NO_PAD.decode(key).ok()?,
    })
}
