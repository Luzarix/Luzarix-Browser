//! The choice of a profile's release, case by case, and the order in which releases reach the profiles.

mod choice;
mod shares;

use std::path::PathBuf;

use lb_api::methods::engines::info::EngineChannel;
use lb_api::methods::service::settings::EnginePace;
use lb_formats::engine_manifest::{ReleasePace, WithdrawnRelease};
use lb_profile_schema::{EngineVersion, ProfileId, Timestamp};
use time::macros::datetime;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use super::{Rollout, place};
use crate::store::EngineInstall;

const NOW: OffsetDateTime = datetime!(2027-01-10 12:00 UTC);

/// `160` is 160.0.1.1; a whole version is itself.
fn version(text: &str) -> EngineVersion {
    match text.contains('.') {
        true => EngineVersion(text.into()),
        false => EngineVersion(format!("{text}.0.1.1")),
    }
}

/// An installed release of build 1, published `hours` ago.
fn release(text: &str, hours: i64) -> EngineInstall {
    EngineInstall {
        version: version(text),
        channel: EngineChannel::Release,
        executable: PathBuf::from("chrome.exe"),
        build: Some(1),
        installed_at: None,
        released_at: Some(Timestamp(NOW - Duration::hours(hours))),
        pace: Some(ReleasePace::Careful),
        folder: PathBuf::from(format!("release-{text}")),
    }
}

fn withdrawn(text: &str, build: u32) -> WithdrawnRelease {
    WithdrawnRelease {
        version: version(text),
        build,
        reason: Some("sites can tell it".into()),
    }
}

fn rollout(withdrawn: &[WithdrawnRelease]) -> Rollout {
    Rollout {
        withdrawn: withdrawn.to_vec(),
        pace: EnginePace::StepByStep,
        now: NOW,
    }
}

/// Profile ids as if drawn at random, the same in every run (SplitMix64).
fn ids(count: usize) -> impl Iterator<Item = ProfileId> {
    let mut state = 0x4c75_7a61_7269_7821_u64;
    let mut next = move || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    };
    std::iter::repeat_with(move || ProfileId(Uuid::from_u64_pair(next(), next()))).take(count)
}

/// A profile whose place is within `places` for every one of the `installs`.
fn profile_at(installs: &[EngineInstall], places: std::ops::Range<u8>) -> ProfileId {
    let there = |id: &ProfileId| {
        let place = |install: &EngineInstall| place(id, &install.version);
        installs.iter().all(|i| places.contains(&place(i)))
    };
    ids(100_000).find(there).expect("a profile at these places")
}
