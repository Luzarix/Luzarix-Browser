//! Which release a profile gets. The cases are rows of a table:
//!
//! `installed | withdrawn | ran on | its turn | gets | what it is about`
//!
//! `160-2@24h` is build 2 of version 160, published 24 hours ago; `@24h/quick` one of the quick pace, `@old` one from long
//! ago, `@?` one without a release time. The turn: `first` is a profile among the first 5 %, `last` one of the last 30 %.

use lb_api::methods::service::settings::EnginePace;
use time::Duration;

use super::super::{NoRelease, Rollout};
use super::*;

fn numbers(token: &str) -> (&str, u32) {
    let (version, build) = token.split_once('-').expect("version-build");
    (version, build.parse().expect("a build number"))
}

fn installed(token: &str) -> EngineInstall {
    let (name, age) = token.split_once('@').expect("name@age");
    let (text, build) = numbers(name);
    let (age, pace) = match age.split_once('/') {
        Some((age, _)) => (age, ReleasePace::Quick),
        None => (age, ReleasePace::Careful),
    };
    let hours = age.strip_suffix('h').and_then(|hours| hours.parse().ok());
    let install = EngineInstall {
        build: Some(build),
        pace: Some(pace),
        ..release(text, hours.unwrap_or(9000))
    };
    match age {
        "?" => EngineInstall {
            released_at: None,
            pace: None,
            ..install
        },
        _ => install,
    }
}

fn check(rows: &[&str]) {
    for row in rows {
        let columns: Vec<&str> = row.split('|').map(str::trim).collect();
        let &[installs, taken_back, ran_on, turn, gets, _] = columns.as_slice() else {
            panic!("six columns: {row}");
        };
        let installs: Vec<EngineInstall> = installs.split_whitespace().map(installed).collect();
        let taken_back: Vec<WithdrawnRelease> = taken_back
            .split_whitespace()
            .map(numbers)
            .map(|(version, build)| withdrawn(version, build))
            .collect();
        let profile = match turn {
            "first" => profile_at(&installs, 0..5),
            _ => profile_at(&installs, 70..100),
        };
        let used = (!ran_on.is_empty()).then(|| version(ran_on));
        let chosen = rollout(&taken_back).choose(&installs, &profile, used.as_ref());
        let wanted = (gets != "none").then(|| numbers(gets));
        let wanted = wanted.map(|(text, build)| (version(text), Some(build)));
        let got = chosen.map(|install| (install.version.clone(), install.build));
        assert_eq!(got.ok(), wanted, "{row}");
    }
}

#[test]
fn a_release_reaches_the_profiles_step_by_step() {
    check(&[
        "160-1@0h                   | |     | last  | 160-1 | one engine, a new profile",
        "160-1@0h                   | | 159 | last  | 160-1 | one engine, a used profile",
        "                           | |     | first | none  | nothing is installed",
        "160-1@1h 159-1@old         | | 159 | first | 160-1 | the first day, its turn",
        "160-1@1h 159-1@old         | | 159 | last  | 159-1 | the first day, not yet",
        "160-1@1h 159-1@old         | |     | last  | 159-1 | the first day, a new profile",
        "160-1@167h 159-1@old       | | 159 | last  | 159-1 | the last hour of the seventh day",
        "160-1@168h 159-1@old       | | 159 | last  | 160-1 | after seven days",
        "160-1@47h/quick 159-1@old  | | 159 | last  | 159-1 | quick, the last hour of the second day",
        "160-1@48h/quick 159-1@old  | | 159 | last  | 160-1 | quick, after two days",
        "160-1@? 159-1@old          | | 159 | last  | 160-1 | installed before there were steps",
        "161-1@1h 160-1@72h 159-1@? | | 159 | last  | 159-1 | two releases under way",
        "161-1@1h 160-1@72h         | |     | last  | 160-1 | two under way and nothing else: the older one",
        "159-1@old 160-1@168h       | |     | last  | 160-1 | the order of the folders does not matter",
    ]);
}

#[test]
fn a_profile_never_gets_a_younger_browser() {
    check(&[
        "160-1@1h 159-1@old | | 160       | last  | 160-1 | it had the engine once",
        "159-1@old          | | 160       | first | none  | only an older one is left",
        "159-1@old          | | 159.0.1.2 | first | none  | only an older one of the same Chrome is left",
        "161-1@1h 159-1@old | | 160       | last  | 161-1 | its own is gone: the next one before its turn",
    ]);
    let installs = [release("159", 9000)];
    let refused = rollout(&[]).choose(
        &installs,
        &profile_at(&installs, 0..100),
        Some(&version("160")),
    );
    let older = NoRelease::Older {
        used: version("160"),
        newest: version("159"),
    };
    assert_eq!(refused, Err(older));
}

#[test]
fn a_repair_reaches_the_profiles_of_its_version_at_once() {
    check(&[
        "160-2@1h 160-1@72h 159-1@old | | 160 | last  | 160-2 | it ran on the version",
        "160-2@1h 160-1@72h 159-1@old | | 159 | first | 160-2 | it did not, its turn",
        "160-2@1h 160-1@72h 159-1@old | | 159 | last  | 159-1 | it did not, not yet",
        "160-2@1h 160-1@72h 159-1@old | 160-1 | 160 | last | 160-2 | the first build was taken back",
        "160-2@1h 160-1@72h 159-1@old | 160-2 | 160 | last | 160-1 | the repair was taken back",
    ]);
}

#[test]
fn nobody_moves_to_a_withdrawn_release() {
    check(&[
        "160-1@old 159-1@old            | 160-1 |     | first | 159-1 | a new profile",
        "160-1@old 159-1@old            | 160-1 | 159 | first | 159-1 | a profile of the one before",
        "160-1@old 159-1@old            | 160-1 | 160 | last  | 160-1 | it ran on it: only an older one is left",
        "162-1@1h 161-1@72h 160-1@old   | 160-1 | 160 | last  | 161-1 | two newer ones: the one proven longer",
        "161-1@1h 160-1@old             | 160-1 161-1 | 160 | last | 160-1 | the newer one was taken back too",
        "161-1@1h 160-1@old 159-1@old   | 160-1 | 160 | last  | 161-1 | a newer one, at once",
        "161-1@1h 160-1@old 159-1@old   | 160-1 | 159 | last  | 159-1 | it never ran on it: not yet",
        "161-1@168h 160-1@old 159-1@old | 160-1 | 160 | last  | 161-1 | a newer one for everybody",
        "161-1@1h 160-1@1h              | 160-1 |     | last  | 161-1 | a fresh one is all there is",
        "160-1@1h                       | 160-1 | 160 | last  | 160-1 | the only one, the profile ran on it",
        "160-1@1h                       | 160-1 |     | first | none  | the only one",
        "160-1@old 159-1@old  | 160-1 | 159.0.1.2 | first | none  | the only one that is new enough",
    ]);
}

#[test]
fn a_withdrawn_only_engine_says_so() {
    let list = [withdrawn("160", 1)];
    let installs = [release("160", 1)];
    let profile = profile_at(&installs, 0..100);
    let refused = rollout(&list)
        .choose(&installs, &profile, None)
        .expect_err("taken back");
    assert_eq!(refused, NoRelease::Withdrawn(list[0].clone()));
    assert_eq!(
        refused.to_string(),
        "engine 160.0.1.1 was withdrawn (sites can tell it); another one is needed (engines.install)"
    );
}

/// The version a profile gets from a release of this moment and one of long ago.
fn beside_a_fresh_one(rollout: &Rollout, turn: std::ops::Range<u8>, used: &str) -> String {
    let installs = [release("160", 0), release("159", 9000)];
    let profile = profile_at(&installs, turn);
    let chosen = rollout.choose(&installs, &profile, Some(&version(used)));
    chosen.expect("an engine").version.0.clone()
}

#[test]
fn a_slow_clock_does_not_stop_a_release() {
    let slow = Rollout {
        now: NOW - Duration::days(4000),
        ..rollout(&[])
    };
    let gets = |turn, used| beside_a_fresh_one(&slow, turn, used);
    assert_eq!(gets(0..5, "159"), "160.0.1.1", "as on the first day");
    assert_eq!(gets(70..100, "159"), "159.0.1.1");
    assert_eq!(gets(70..100, "160"), "160.0.1.1", "set back later on");
}

/// Nothing on the computer tells a clock that is ahead from a release that is old.
#[test]
fn a_clock_ahead_brings_a_release_sooner() {
    let ahead = Rollout {
        now: NOW + Duration::days(7),
        ..rollout(&[])
    };
    assert_eq!(beside_a_fresh_one(&ahead, 70..100, "159"), "160.0.1.1");
}

#[test]
fn at_once_gives_the_newest_to_everybody() {
    let at_once = |withdrawn: &[WithdrawnRelease]| Rollout {
        pace: EnginePace::AtOnce,
        ..rollout(withdrawn)
    };
    let last = |rollout: &Rollout| beside_a_fresh_one(rollout, 70..100, "159");
    assert_eq!(last(&at_once(&[])), "160.0.1.1");
    let list = [withdrawn("160", 1)];
    assert_eq!(last(&at_once(&list)), "159.0.1.1", "not a withdrawn one");
}

#[test]
fn a_development_build_is_never_chosen() {
    let dev = EngineInstall {
        channel: EngineChannel::Dev,
        build: None,
        ..release("161", 9000)
    };
    let installs = [dev, release("159", 9000)];
    let profile = profile_at(&installs, 0..100);
    let chosen = rollout(&[]).choose(&installs, &profile, None);
    assert_eq!(chosen.expect("the release").version, version("159"));
}
