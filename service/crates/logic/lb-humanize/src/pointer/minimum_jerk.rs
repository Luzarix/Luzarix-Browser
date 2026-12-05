//! The minimum-jerk profile of an aimed move (Flash and Hogan 1985): position `10τ³ − 15τ⁴ + 6τ⁵` of normalised time
//! `τ`, a bell-shaped speed peaking at 1.875 × the mean. People reach the peak a little before half time and spend
//! longer slowing down: time is warped so the peak falls at `peak` (0.3–0.5).

/// Share of the way covered at normalised time `tau` (0–1).
pub fn progress(tau: f64) -> f64 {
    let t = tau.clamp(0.0, 1.0);
    t * t * t * (10.0 - 15.0 * t + 6.0 * t * t)
}

/// `tau` warped so the speed peaks at `peak` instead of 0.5: `τ^k` with `0.5 = peak^k`.
pub fn warp(tau: f64, peak: f64) -> f64 {
    let exponent = 0.5f64.ln() / peak.clamp(0.2, 0.8).ln();
    tau.clamp(0.0, 1.0).powf(exponent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_profile_starts_and_ends_at_rest() {
        assert_eq!(progress(0.0), 0.0);
        assert!((progress(1.0) - 1.0).abs() < 1e-12);
        assert!((progress(0.5) - 0.5).abs() < 1e-12);
        let speed = |t: f64| (progress(t + 1e-6) - progress(t)) / 1e-6;
        assert!(speed(0.0) < 1e-3 && speed(1.0 - 1e-6) < 1e-3);
        assert!((speed(0.5) - 1.875).abs() < 1e-3, "peak 1.875 × mean");
    }

    #[test]
    fn warping_moves_the_peak_earlier() {
        assert!((warp(0.4, 0.4) - 0.5).abs() < 1e-12);
        assert_eq!((warp(0.0, 0.4), warp(1.0, 0.4)), (0.0, 1.0));
    }
}
