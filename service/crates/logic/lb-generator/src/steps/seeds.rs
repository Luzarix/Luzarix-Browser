//! Noise settings: the request's seed is the profile's noise seed and identifier salt. Every noise switch is off
//! (ADR 0010): profiles differ inside rendering, as real PCs do; noise after rendering is what detection sites catch.

use lb_profile_schema::Seed;
use lb_profile_schema::noise::Noise;

/// The noise settings of a model.
pub fn noise(seed: &Seed) -> Noise {
    Noise {
        seed: seed.clone(),
        canvas: false,
        webgl: false,
        audio: false,
        client_rects: false,
    }
}
