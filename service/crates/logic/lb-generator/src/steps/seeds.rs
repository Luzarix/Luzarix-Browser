//! Noise settings: the request's seed drives canvas, WebGL and audio noise; client-rect noise stays off by default
//! (register row 13).

use lb_profile_schema::Seed;
use lb_profile_schema::noise::Noise;

/// The noise settings of a model.
pub fn noise(seed: &Seed) -> Noise {
    Noise {
        seed: seed.clone(),
        canvas: true,
        webgl: true,
        audio: true,
        client_rects: false,
    }
}
