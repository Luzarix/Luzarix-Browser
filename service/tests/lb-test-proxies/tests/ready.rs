//! Connections that wait logged in at a SOCKS5 proxy: the next target takes one, another follows; they are never needed:
//! a proxy that closed them is asked on a connection of its own; they end with the route.

mod common;

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{address, by_name, echo_through, options, settings, table};
use lb_api::methods::proxies::info::ProxyProtocol;
use lb_test_proxies::echo::tcp_echo;
use lb_test_proxies::socks5::socks5_proxy;
use lb_upstream::{Settings, Upstream, for_proxy};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;

/// A door before a proxy that counts who comes and can throw everybody out.
struct Door {
    address: SocketAddr,
    came: Arc<AtomicUsize>,
    inside: Arc<Mutex<JoinSet<()>>>,
}

impl Door {
    async fn before(proxy: SocketAddr) -> Door {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = listener.local_addr().expect("address");
        let (came, inside) = (Arc::new(AtomicUsize::new(0)), Arc::default());
        let door = Door {
            address,
            came,
            inside,
        };
        let (came, inside) = (door.came.clone(), door.inside.clone());
        tokio::spawn(async move {
            while let Ok((mut client, _)) = listener.accept().await {
                came.fetch_add(1, Ordering::Relaxed);
                inside.lock().expect("the guests").spawn(async move {
                    let mut proxy = TcpStream::connect(proxy).await.expect("proxy");
                    let _ = tokio::io::copy_bidirectional(&mut client, &mut proxy).await;
                });
            }
        });
        door
    }

    fn came(&self) -> usize {
        self.came.load(Ordering::Relaxed)
    }

    /// Those inside now.
    fn inside(&self) -> usize {
        let mut inside = self.inside.lock().expect("the guests");
        while inside.try_join_next().is_some() {}
        inside.len()
    }

    /// Waits until `is_so`.
    async fn wait(&self, is_so: impl Fn(&Door) -> bool) {
        let limit = tokio::time::timeout(Duration::from_secs(5), async {
            while !is_so(self) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        });
        let (came, inside) = (self.came(), self.inside());
        assert!(limit.await.is_ok(), "{came} came, {inside} inside");
    }
}

/// A SOCKS5 proxy with a login behind a door, and the way through it with two connections ready.
async fn way() -> (Door, Arc<dyn Upstream>, lb_test_proxies::TestServer) {
    let login = Some(("user", "secret"));
    let proxy = socks5_proxy(options(login, false)).await;
    let door = Door::before(proxy.address).await;
    let mut address = address(ProxyProtocol::Socks5, &proxy, login);
    address.port = door.address.port();
    let settings = Settings {
        ready: 2,
        ..settings(table())
    };
    (door, for_proxy(&address, &settings).expect("proxy"), proxy)
}

#[tokio::test]
async fn the_next_target_takes_a_waiting_connection() {
    let echo = tcp_echo().await;
    let (door, way, proxy) = way().await;
    echo_through(way.as_ref(), &by_name(echo.address))
        .await
        .expect("the first");
    door.wait(|door| door.came() == 3 && door.inside() == 2)
        .await;
    // Let the logins end: a connection is ready only then.
    tokio::time::sleep(Duration::from_millis(100)).await;
    for came in [4, 5] {
        echo_through(way.as_ref(), &by_name(echo.address))
            .await
            .expect("the next");
        door.wait(|door| door.came() == came && door.inside() == 2)
            .await;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(proxy.seen.all().len(), 3, "the proxy was asked for targets");
    drop(way);
    door.wait(|door| door.inside() == 0).await;
}

#[tokio::test]
async fn a_proxy_that_closed_the_waiting_ones_is_asked_anew() {
    let echo = tcp_echo().await;
    let (door, way, _proxy) = way().await;
    for _ in 0..3 {
        echo_through(way.as_ref(), &by_name(echo.address))
            .await
            .expect("a target");
        tokio::time::sleep(Duration::from_millis(100)).await;
        door.inside.lock().expect("the guests").abort_all();
    }
}
