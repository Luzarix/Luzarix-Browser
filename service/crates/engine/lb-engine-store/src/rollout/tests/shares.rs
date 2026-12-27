//! The shares by age, the order of the profiles, what `engines.list` says and which engines stay on the disk.

use super::super::{EVERYBODY, share};
use super::*;

const VERSION: &str = "160.0.8200.40";

#[test]
fn the_share_grows_by_age() {
    let hours = |pace, hours| share(pace, Duration::hours(hours));
    let careful = [
        (-9000, 5),
        (0, 5),
        (23, 5),
        (24, 15),
        (47, 15),
        (48, 40),
        (95, 40),
        (96, 70),
        (167, 70),
        (168, 100),
        (90_000, 100),
    ];
    for (age, percent) in careful {
        assert_eq!(
            hours(ReleasePace::Careful, age),
            percent,
            "careful, {age} h"
        );
    }
    for (age, percent) in [(-1, 25), (0, 25), (23, 25), (24, 60), (47, 60), (48, 100)] {
        assert_eq!(hours(ReleasePace::Quick, age), percent, "quick, {age} h");
    }
}

#[test]
fn about_the_wanted_share_of_the_profiles_is_chosen() {
    let old = release("159.0.8154.58", 9000);
    for (age, percent) in [(0, 5), (30, 15), (72, 40), (120, 70), (168, 100)] {
        let installs = [release(VERSION, age), old.clone()];
        let took = ids(10_000)
            .filter(|id| {
                let chosen = rollout(&[]).choose(&installs, id, Some(&old.version));
                chosen.is_ok_and(|install| install.version.0 == VERSION)
            })
            .count();
        let wanted = percent * 100;
        assert!(
            took.abs_diff(wanted) <= 200,
            "{age} h: {took} of 10 000, not about {wanted}"
        );
    }
}

#[test]
fn a_profile_that_got_a_release_never_loses_it() {
    let old = release("159.0.8154.58", 9000);
    for id in ids(500) {
        let mut had = false;
        for age in (0..200).step_by(8) {
            let installs = [release(VERSION, age), old.clone()];
            let chosen = rollout(&[]).choose(&installs, &id, Some(&old.version));
            let has = chosen.expect("an engine").version.0 == VERSION;
            assert!(has || !had, "{id:?} lost the release after {age} h");
            had = has;
        }
        assert!(had, "{id:?} never got the release");
    }
}

#[test]
fn the_first_profiles_of_the_next_version_are_others() {
    let (one, two) = (version(VERSION), version("161.0.8250.10"));
    let first = |v: &EngineVersion| -> Vec<ProfileId> {
        ids(10_000).filter(|id| place(id, v) < 5).collect()
    };
    let before = first(&one);
    let again = first(&two).iter().filter(|id| before.contains(id)).count();
    assert!(again < 60, "{again} of about 500 are first again");
}

/// Another order in a later service would move profiles to a release before their turn.
#[test]
fn the_place_of_a_profile_is_the_same_in_every_service() {
    let known = ProfileId(Uuid::from_u128(0x0193_d1a2_5b7c_7000_8000_0000_0000_0001));
    let places = [VERSION, "161.0.8250.10"].map(|v| place(&known, &version(v)));
    assert_eq!(places, [51, 20]);
}

#[test]
fn the_list_says_how_far_a_release_has_come() {
    let installs = [
        release("161.0.8250.10", 30),
        release(VERSION, 50),
        release("159.0.8154.58", 60),
    ];
    let list = [withdrawn(VERSION, 1)];
    let rollout = rollout(&list);
    let reach = |install| rollout.reach(&installs, install);
    let newest = reach(&installs[0]).expect("under way");
    assert_eq!(newest.percent, 15);
    assert_eq!(
        newest.everybody_at,
        Some(Timestamp(NOW + Duration::hours(7 * 24 - 30)))
    );
    assert_eq!(reach(&installs[1]), None, "taken back");
    let oldest = reach(&installs[2]).expect("the oldest");
    assert_eq!(
        (oldest.percent, oldest.everybody_at),
        (EVERYBODY, None),
        "takes everybody else"
    );
    let at_once = Rollout {
        pace: EnginePace::AtOnce,
        ..rollout
    };
    let newest = at_once.reach(&installs, &installs[0]).expect("everybody");
    assert_eq!((newest.percent, newest.everybody_at), (EVERYBODY, None));
}

#[test]
fn an_engine_stays_as_long_as_a_profile_may_need_it() {
    let kept = |list: &[WithdrawnRelease], installs: &[EngineInstall]| -> Vec<u32> {
        let rollout = rollout(list);
        let major = |i: &&EngineInstall| i.version.parts().unwrap_or_default()[0];
        rollout.kept(installs).iter().map(major).collect()
    };
    let engine = |major: u32, hours| release(&major.to_string(), hours);
    let settled = 9000;
    let row = |first, second| {
        [
            engine(161, first),
            engine(160, second),
            engine(159, settled),
            engine(158, settled),
        ]
    };
    assert_eq!(
        kept(&[], &row(200, settled)),
        [161, 160],
        "one to go back to"
    );
    assert_eq!(kept(&[], &row(1, settled)), [161, 160]);
    assert_eq!(kept(&[], &row(1, 50)), [161, 160, 159], "two under way");
    let newest = [withdrawn("161", 1)];
    assert_eq!(kept(&newest, &row(200, settled)), [161, 160, 159]);
    let second = [withdrawn("160", 1)];
    assert_eq!(
        kept(&second, &row(1, settled)),
        [161, 160, 159],
        "still under way"
    );
    assert_eq!(
        kept(&second, &row(200, settled)),
        [161, 159],
        "nobody goes back to a withdrawn one"
    );
}
