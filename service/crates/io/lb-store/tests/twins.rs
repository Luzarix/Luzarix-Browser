//! Which profiles sites can take for one computer (ADR 0018), counted over the list of profiles.

mod support;

use lb_profile_schema::Profile;
use lb_profile_schema::device::look::{Look, Twins};
use lb_profile_schema::network::{ProxyId, Route, TorRoute};
use lb_store::StoreLayout;
use lb_store::profiles::ProfileStore;
use support::{profile, scratch};

fn proxy(number: u128) -> Route {
    Route::Proxy(ProxyId(uuid::Uuid::from_u128(number)))
}

/// A profile on `route` with other values where `change` sets them.
fn changed(name: &str, route: Route, change: impl FnOnce(&mut Profile)) -> Profile {
    let mut made = profile(name);
    made.network.route = route;
    change(&mut made);
    made
}

#[test]
fn profiles_are_counted_by_what_ties_them_together() {
    let (store, _) = ProfileStore::open(StoreLayout::new(scratch("twins"))).expect("open");
    let first = changed("First", proxy(1), |_| {});
    let look = Look::of(&first.device);
    let count = |route: Route| store.twins(&look, &route, Some(&first.id));
    store.create(&first).expect("create");
    assert_eq!(count(proxy(1)), Twins::default(), "not its own twin");
    let other_cores = |p: &mut Profile| p.device.cpu.cores += 2;
    let elsewhere = changed("Elsewhere", proxy(2), |_| {});
    let neighbour = changed("Neighbour", proxy(1), other_cores);
    store.create(&elsewhere).expect("create");
    store.create(&neighbour).expect("create");
    let known_anywhere = Twins {
        anywhere: 1,
        at_one_address: 0,
        lookalikes: 1,
    };
    assert_eq!(count(proxy(1)), known_anywhere);
    assert_eq!(
        count(Route::Direct),
        known_anywhere,
        "no proxy is another address"
    );
    let at_one_address = 1;
    assert_eq!(
        count(proxy(2)),
        Twins {
            at_one_address,
            ..known_anywhere
        }
    );
    store.delete(&elsewhere.id).expect("delete");
    assert_eq!(count(proxy(1)), Twins::default());
}

#[test]
fn profiles_in_tor_share_no_address() {
    let (store, _) = ProfileStore::open(StoreLayout::new(scratch("twins-tor"))).expect("open");
    let tor = || Route::Tor(TorRoute::default());
    let first = changed("First", tor(), |_| {});
    let second = changed("Second", tor(), |_| {});
    store.create(&second).expect("create");
    let twins = store.twins(&Look::of(&first.device), &tor(), Some(&first.id));
    assert_eq!((twins.anywhere, twins.at_one_address), (1, 0));
}
