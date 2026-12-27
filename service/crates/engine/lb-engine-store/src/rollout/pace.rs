//! How fast a release reaches the profiles: the share of them by its age, and the place of a profile in that order.

use lb_formats::engine_manifest::ReleasePace;
use lb_profile_schema::{EngineVersion, ProfileId};
use sha2::{Digest, Sha256};
use time::Duration;

/// The share, in per cent, of a release that has reached every profile.
pub const EVERYBODY: u8 = 100;

/// The share of the profiles until a number of days after the release; after the last one all of them.
type Steps = &'static [(i64, u8)];

const CAREFUL: Steps = &[(1, 5), (2, 15), (4, 40), (7, 70)];
const QUICK: Steps = &[(1, 25), (2, 60)];

fn steps(pace: ReleasePace) -> Steps {
    match pace {
        ReleasePace::Careful => CAREFUL,
        ReleasePace::Quick => QUICK,
    }
}

/// The share of the profiles a release of this age has reached, 0–100. It never gets smaller. A release from the future
/// (a clock that is slow) is one of the first day.
pub fn share(pace: ReleasePace, age: Duration) -> u8 {
    steps(pace)
        .iter()
        .find(|(days, _)| age < Duration::days(*days))
        .map_or(EVERYBODY, |(_, share)| *share)
}

/// How long after its release a release has reached every profile.
pub(super) fn whole(pace: ReleasePace) -> Duration {
    let days = steps(pace).last().map_or(0, |(days, _)| *days);
    Duration::days(days)
}

/// The place of a profile in the order in which a Chromium version reaches the profiles, 0–99: a release takes those
/// below its share. It is the same for every build of the version, on every computer and at any time, and another one for
/// the next version: the first profiles are not always the same.
pub fn place(profile: &ProfileId, version: &EngineVersion) -> u8 {
    let digest = Sha256::new()
        .chain_update(profile.0.as_bytes())
        .chain_update(version.0.as_bytes())
        .finalize();
    let number = digest
        .iter()
        .take(8)
        .fold(0u64, |number, byte| (number << 8) | u64::from(*byte));
    u8::try_from(number % u64::from(EVERYBODY)).unwrap_or(EVERYBODY)
}
