//! The profile's position: the GeoIP city centre moved by a random offset within the database's accuracy (at most
//! 25 km), the same for the same profile seed. The reported accuracy is that of a Wi-Fi based fix.

use lb_generator::random::Draws;
use lb_profile_schema::Seed;
use lb_profile_schema::geolocation::Coordinates;

/// Metres per degree of latitude.
const METRES_PER_DEGREE: f64 = 111_320.0;
/// The largest offset from the centre.
const LONGEST_OFFSET_M: f64 = 25_000.0;
/// The offset radius when the database gives no accuracy.
const UNKNOWN_ACCURACY_M: f64 = 10_000.0;

/// A position near `latitude`, `longitude` for a profile with `seed`; `accuracy_km` is the database's radius.
pub fn position(
    latitude: f64,
    longitude: f64,
    accuracy_km: Option<u16>,
    seed: &Seed,
) -> Coordinates {
    let mut draws = Draws::new(seed, "geolocation");
    let radius = accuracy_km
        .map_or(UNKNOWN_ACCURACY_M, |km| f64::from(km) * 1000.0)
        .min(LONGEST_OFFSET_M);
    let distance = radius * draws.unit().sqrt();
    let bearing = draws.unit() * std::f64::consts::TAU;
    let north = distance * bearing.cos() / METRES_PER_DEGREE;
    let east =
        distance * bearing.sin() / (METRES_PER_DEGREE * latitude.to_radians().cos().max(0.01));
    Coordinates {
        latitude: (latitude + north).clamp(-90.0, 90.0),
        longitude: wrap(longitude + east),
        accuracy_m: f64::from(draws.between(25, 150)),
    }
}

fn wrap(longitude: f64) -> f64 {
    if longitude > 180.0 {
        longitude - 360.0
    } else if longitude < -180.0 {
        longitude + 360.0
    } else {
        longitude
    }
}
