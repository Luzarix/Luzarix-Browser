//! TLS of the network listener: the certificate is this installation's own, clients pin its fingerprint; nothing
//! goes over the port in the clear. On loopback, which works the same as any other address.

#![cfg(windows)]

mod support;

use std::sync::{Arc, Mutex};

use futures_util::{SinkExt, StreamExt};
use lb_server::network::tls::TlsIdentity;
use lb_server::{MethodTable, NetworkSettings};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, Error, NamedGroup, SignatureScheme};
use serde_json::Value;
use support::network::{TOKEN, connect, hello, settings};
use support::server;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_tungstenite::tungstenite::Message;

/// Takes any certificate and keeps it, as a client does that shows the fingerprint to the user.
#[derive(Debug, Default)]
struct Shown(Mutex<Vec<u8>>);

impl ServerCertVerifier for Shown {
    fn verify_server_cert(
        &self,
        certificate: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        *self.0.lock().expect("lock") = certificate.to_vec();
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Err(Error::General("TLS 1.3 expected".into()))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let known = rustls::crypto::aws_lc_rs::default_provider().signature_verification_algorithms;
        rustls::crypto::verify_tls13_signature(message, certificate, signature, &known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        rustls::crypto::aws_lc_rs::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn client_config(verifier: Arc<Shown>) -> ClientConfig {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("versions")
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth()
}

#[tokio::test]
async fn a_client_sees_the_certificate_the_user_sees() {
    let (server, _) = server(MethodTable::new());
    let identity = TlsIdentity::generate().expect("identity");
    let with_tls = NetworkSettings {
        tls: Some(identity.clone()),
        ..settings()
    };
    let access = server.listen(with_tls).await.expect("listen");
    let shown = Arc::new(Shown::default());
    let stream = TcpStream::connect(access.address()).await.expect("tcp");
    let name = ServerName::try_from("localhost").expect("name");
    let stream = TlsConnector::from(Arc::new(client_config(shown.clone())))
        .connect(name, stream)
        .await
        .expect("TLS");
    let exchange = stream.get_ref().1.negotiated_key_exchange_group();
    let exchange = exchange.map(|group| group.name());
    assert_eq!(exchange, Some(NamedGroup::X25519MLKEM768));
    let url = format!("wss://{}/", access.address());
    let (mut socket, _) = tokio_tungstenite::client_async(url, stream)
        .await
        .expect("WebSocket");
    let first = Message::text(hello(Some(TOKEN), &[]).to_string());
    socket.send(first).await.expect("send");
    let answer = socket.next().await.expect("answer").expect("message");
    let answer: Value = serde_json::from_str(answer.to_text().expect("text")).expect("json");
    assert_eq!(answer["result"]["version"], "1.0");
    let certificate = shown.0.lock().expect("lock").clone();
    let seen = TlsIdentity {
        certificate,
        key: Vec::new(),
    };
    assert_eq!(seen.fingerprint(), identity.fingerprint());
    let plain = connect(access.address(), &[]).await;
    assert_eq!(plain.err(), Some(0), "no plain WebSocket on this port");
}

#[test]
fn every_installation_has_its_own_certificate() {
    let one = TlsIdentity::generate().expect("one");
    let other = TlsIdentity::generate().expect("other");
    assert_ne!(one.fingerprint(), other.fingerprint());
    assert_eq!(one.fingerprint().len(), 32 * 3 - 1);
    assert!(one.usable());
    let mixed = TlsIdentity {
        certificate: one.certificate.clone(),
        key: Vec::new(),
    };
    assert!(!mixed.usable());
    assert_eq!(
        format!("{one:?}"),
        format!("TlsIdentity({:?})", one.fingerprint()),
        "the key is not shown"
    );
}
