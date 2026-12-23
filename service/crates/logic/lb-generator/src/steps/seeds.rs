//! The profile's seed: the request's seed is the profile's salt. It adds no noise (ADR 0010): profiles differ inside
//! rendering, as real PCs do.

use lb_profile_schema::Seed;
use lb_profile_schema::noise::Noise;

/// The `noise` section of a model: the seed alone.
pub fn noise(seed: &Seed) -> Noise {
    Noise { seed: seed.clone() }
}
