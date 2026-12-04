//! QUIC for relay tests: an echo server (quinn, the test identity) and a client whose datagrams go
//! through a UDP association — the way the engine's QUIC goes through the gateway.

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use lb_socks::Destination;
use lb_upstream::UdpAssociation;
use quinn::{ClientConfig, Endpoint, ServerConfig};
use rustls::RootCertStore;
use tokio::net::UdpSocket;
use tokio::task::JoinHandle;

use crate::identity::{root_der, server_chain};

/// A QUIC server on `127.0.0.1` that echoes every bidirectional stream.
pub fn quic_echo_server() -> (SocketAddr, Endpoint) {
    let (chain, key) = server_chain();
    let config = ServerConfig::with_single_cert(chain, key).expect("server config");
    let endpoint = Endpoint::server(config, (Ipv4Addr::LOCALHOST, 0).into()).expect("endpoint");
    let address = endpoint.local_addr().expect("address");
    let server = endpoint.clone();
    tokio::spawn(async move {
        while let Some(incoming) = server.accept().await {
            tokio::spawn(async move {
                let Ok(connection) = incoming.await else {
                    return;
                };
                while let Ok((mut send, mut recv)) = connection.accept_bi().await {
                    let Ok(data) = recv.read_to_end(1 << 20).await else {
                        return;
                    };
                    let _ = send.write_all(&data).await;
                    let _ = send.finish();
                }
            });
        }
    });
    (address, endpoint)
}

/// A local UDP socket whose datagrams `association` carries to `server` and back; returns its address.
async fn shim(association: UdpAssociation, server: Destination) -> (SocketAddr, JoinHandle<()>) {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("bind");
    let address = socket.local_addr().expect("address");
    let task = tokio::spawn(async move {
        let (mut out, mut back) = (vec![0u8; 65_536], vec![0u8; 65_536]);
        let mut scratch = Vec::new();
        let mut client = None;
        loop {
            tokio::select! {
                got = socket.recv_from(&mut out) => {
                    let Ok((size, from)) = got else { return };
                    client = Some(from);
                    let _ = association.send(&server, &out[..size], &mut scratch).await;
                }
                got = association.recv(&mut back) => {
                    let Ok((_, payload)) = got else { return };
                    if let Some(client) = client {
                        let _ = socket.send_to(&back[payload], client).await;
                    }
                }
            }
        }
    });
    (address, task)
}

/// Sends `message` on a QUIC stream to `server` through `association`; returns what came back.
pub async fn quic_round_trip(
    association: UdpAssociation,
    server: SocketAddr,
    message: &[u8],
) -> Vec<u8> {
    let (through, task) = shim(association, Destination::from(server)).await;
    let mut roots = RootCertStore::empty();
    roots.add(root_der()).expect("root");
    let config = ClientConfig::with_root_certificates(Arc::new(roots)).expect("client config");
    let mut endpoint = Endpoint::client((Ipv4Addr::LOCALHOST, 0).into()).expect("endpoint");
    endpoint.set_default_client_config(config);
    let connection = endpoint
        .connect(through, "localhost")
        .expect("connect")
        .await
        .expect("QUIC handshake");
    let (mut send, mut recv) = connection.open_bi().await.expect("stream");
    send.write_all(message).await.expect("write");
    send.finish().expect("finish");
    let back = recv.read_to_end(1 << 20).await.expect("read");
    connection.close(0u32.into(), b"done");
    endpoint.wait_idle().await;
    task.abort();
    back
}
