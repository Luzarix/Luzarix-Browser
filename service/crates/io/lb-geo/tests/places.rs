//! The fixture database (`tools/geo/make_test_mmdb.py`, documentation address ranges): places of IPv4 and IPv6
//! addresses, languages and time zones from them, positions near them, and whole located exits.

use std::net::IpAddr;

use lb_geo::geolocation::position;
use lb_geo::locale_from_country::{languages, timezone};
use lb_geo::{ExitIps, GeoError, GeoIpDb, locate};
use lb_profile_schema::Seed;
use lb_profile_schema::locale::CountryCode;

fn database() -> GeoIpDb {
    GeoIpDb::from_bytes(include_bytes!("fixtures/city-test.mmdb").to_vec()).expect("fixture")
}

fn ip(text: &str) -> IpAddr {
    text.parse().expect("address")
}

fn seed(n: u8) -> Seed {
    Seed::from_bytes([n; Seed::LEN])
}

#[test]
fn the_database_places_ipv4_and_ipv6_addresses() {
    let db = database();
    let berlin = db.lookup(ip("192.0.2.77")).expect("lookup").expect("known");
    assert_eq!(berlin.country.0, "DE");
    assert_eq!(berlin.city.as_deref(), Some("Berlin"));
    assert_eq!(berlin.position, Some((52.5244, 13.4105)));
    assert_eq!(
        (berlin.accuracy_km, berlin.time_zone.as_deref()),
        (Some(20), None)
    );
    let la = db
        .lookup(ip("198.51.100.200"))
        .expect("lookup")
        .expect("known");
    assert_eq!(la.time_zone.as_deref(), Some("America/Los_Angeles"));
    let japan = db
        .lookup(ip("203.0.113.5"))
        .expect("lookup")
        .expect("known");
    assert_eq!((japan.country.0.as_str(), japan.city), ("JP", None));
    let paris = db
        .lookup(ip("2001:db8::1"))
        .expect("lookup")
        .expect("known");
    assert_eq!(paris.city.as_deref(), Some("Paris"));
    assert!(db.lookup(ip("203.0.113.200")).expect("lookup").is_none());
    assert!(db.lookup(ip("8.8.8.8")).expect("lookup").is_none());
    assert!(GeoIpDb::from_bytes(b"not a database".to_vec()).is_err());
}

#[test]
fn languages_and_time_zones_follow_the_country_and_place() {
    let code = |c: &str| CountryCode(c.into());
    let tags =
        |c: &str| -> Vec<String> { languages(&code(c)).0.into_iter().map(|t| t.0).collect() };
    assert_eq!(tags("DE"), ["de-DE", "de", "en-US", "en"]);
    assert_eq!(tags("US"), ["en-US", "en"]);
    assert_eq!(tags("ZZ"), ["en-US", "en"]);
    assert_eq!(
        timezone(&code("DE"), None, Some((52.52, 13.41))).0,
        "Europe/Berlin"
    );
    assert_eq!(
        timezone(&code("US"), None, Some((34.05, -118.24))).0,
        "America/Los_Angeles"
    );
    assert_eq!(
        timezone(&code("US"), None, Some((40.71, -74.0))).0,
        "America/New_York"
    );
    assert_eq!(
        timezone(&code("US"), Some("America/Chicago"), None).0,
        "America/Chicago"
    );
    assert_eq!(timezone(&code("JP"), None, None).0, "Asia/Tokyo");
    assert_eq!(timezone(&code("ZZ"), None, None).0, "UTC");
}

#[test]
fn positions_stay_near_the_place_and_follow_the_seed() {
    let a = position(52.5244, 13.4105, Some(20), &seed(1));
    assert_eq!(a, position(52.5244, 13.4105, Some(20), &seed(1)));
    assert_ne!(a, position(52.5244, 13.4105, Some(20), &seed(2)));
    for n in 0..200 {
        let p = position(52.5244, 13.4105, Some(20), &seed(n));
        let north_km = (p.latitude - 52.5244) * 111.32;
        let east_km = (p.longitude - 13.4105) * 111.32 * 52.5244_f64.to_radians().cos();
        assert!(north_km.hypot(east_km) <= 20.01, "seed {n}: {p:?}");
        assert!((25.0..=150.0).contains(&p.accuracy_m));
    }
    let far = position(10.0, 179.99, Some(1000), &seed(3));
    assert!((-180.0..=180.0).contains(&far.longitude));
}

#[test]
fn an_exit_is_located_or_reported_unknown() {
    let db = database();
    let exit = ExitIps {
        ips: vec![ip("192.0.2.10"), ip("2001:db8::5")],
        answered: 3,
        asked: 4,
    };
    let located = locate(&exit, &db, true, &seed(9)).expect("located");
    assert_eq!(located.exit.country.0, "DE");
    assert_eq!(located.exit.city.as_deref(), Some("Berlin"));
    assert_eq!(located.exit.ips, exit.ips);
    assert!(located.exit.udp);
    assert_eq!(located.timezone.0, "Europe/Berlin");
    assert_eq!(located.languages.0[0].0, "de-DE");
    assert!(located.geolocation.is_some());
    let unknown = ExitIps {
        ips: vec![ip("8.8.4.4")],
        answered: 1,
        asked: 1,
    };
    assert!(matches!(
        locate(&unknown, &db, false, &seed(9)),
        Err(GeoError::Unknown(_))
    ));
}
