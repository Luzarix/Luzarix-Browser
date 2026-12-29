//! Which release a profile on `latest` runs on now (`docs/reference/engines.md`, ADR 0019). A release reaches a few profiles first
//! and all of them after some days, one that was taken back takes none, and no profile gets a browser younger than the
//! one it had. Everything the decision needs is given to it: nothing here reads the clock or the disk.

mod pace;
#[cfg(test)]
mod tests;

use lb_api::methods::engines::info::EngineChannel;
use lb_api::methods::engines::rollout::EngineRollout;
use lb_api::methods::service::settings::EnginePace;
use lb_formats::engine_manifest::{ReleasePace, WithdrawnRelease};
use lb_profile_schema::{EngineVersion, ProfileId, Timestamp};
use time::OffsetDateTime;

pub use pace::{EVERYBODY, place, share};

use crate::store::EngineInstall;
use crate::versions::{engine_key, older};
use crate::withdrawn::entry;

/// Releases kept for going back: the newest and the one before it.
pub const KEPT_RELEASES: usize = 2;

/// What decides for every profile of the computer.
#[derive(Debug, Clone)]
pub struct Rollout {
    /// The releases that were taken back.
    pub withdrawn: Vec<WithdrawnRelease>,
    /// The user's setting.
    pub pace: EnginePace,
    /// Now, by the computer's clock.
    pub now: OffsetDateTime,
}

/// Why no installed release may run a profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoRelease {
    /// None is installed.
    NoneInstalled,
    /// Every installed one is older than the one the profile ran on.
    Older {
        /// The highest version the profile ran on.
        used: EngineVersion,
        /// The newest installed one.
        newest: EngineVersion,
    },
    /// Those that are new enough were taken back, and the profile did not run on them.
    Withdrawn(WithdrawnRelease),
}

impl std::fmt::Display for NoRelease {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NoRelease::NoneInstalled => {
                f.write_str("no engine release is installed (engines.install)")
            }
            NoRelease::Older { used, newest } => write!(
                f,
                "the profile ran on engine {}; it never runs on an older one ({})",
                used.0, newest.0
            ),
            NoRelease::Withdrawn(release) => {
                write!(f, "engine {} was withdrawn", release.version.0)?;
                if let Some(reason) = &release.reason {
                    write!(f, " ({reason})")?;
                }
                f.write_str("; another one is needed (engines.install)")
            }
        }
    }
}

/// The releases among `installs`, newest first.
fn newest_first(installs: &[EngineInstall]) -> Vec<&EngineInstall> {
    let mut releases: Vec<&EngineInstall> = installs
        .iter()
        .filter(|install| install.channel == EngineChannel::Release)
        .collect();
    releases.sort_by_key(|install| std::cmp::Reverse(engine_key(&install.version, install.build)));
    releases
}

impl Rollout {
    /// The release `profile` runs on now; `used` is the highest version it ever ran on.
    ///
    /// The newest one that is not older than `used`, was not taken back and has reached the profile: by its share, or
    /// because the profile ran on this version already (another build of it is a repair). When there is none, it takes the
    /// oldest one that is young enough and was not taken back: a computer with a single engine starts every profile, and a
    /// profile leaves a withdrawn release at once, as one that is known to be bad is worse than one that is not proven yet.
    /// Only when there is no other does it stay on the withdrawn release it ran on.
    pub fn choose<'i>(
        &self,
        installs: &'i [EngineInstall],
        profile: &ProfileId,
        used: Option<&EngineVersion>,
    ) -> Result<&'i EngineInstall, NoRelease> {
        let releases = newest_first(installs);
        let (mut stays, mut oldest) = (None, None);
        let young_enough =
            |release: &&&EngineInstall| used.is_none_or(|used| !older(&release.version, used));
        for release in releases.iter().filter(young_enough).copied() {
            let ran = used == Some(&release.version);
            if self.taken_back(release).is_some() {
                if ran {
                    stays = stays.or(Some(release));
                }
            } else if ran || place(profile, &release.version) < self.share_of(release) {
                return Ok(release);
            } else {
                oldest = Some(release);
            }
        }
        oldest
            .or(stays)
            .ok_or_else(|| self.why_none(&releases, used))
    }

    /// Every release is too old for the profile, or was taken back before the profile ran on it.
    fn why_none(&self, releases: &[&EngineInstall], used: Option<&EngineVersion>) -> NoRelease {
        let Some(newest) = releases.first() else {
            return NoRelease::NoneInstalled;
        };
        match (used, self.taken_back(newest)) {
            (Some(used), _) if older(&newest.version, used) => NoRelease::Older {
                used: used.clone(),
                newest: newest.version.clone(),
            },
            (_, Some(release)) => NoRelease::Withdrawn(release.clone()),
            _ => NoRelease::NoneInstalled,
        }
    }

    /// How far `install` has come; `None` for a withdrawn release and a development build. The oldest release counts as
    /// one that reached everybody: it takes the profiles no other one has reached.
    pub fn reach(
        &self,
        installs: &[EngineInstall],
        install: &EngineInstall,
    ) -> Option<EngineRollout> {
        let mut usable = newest_first(installs);
        usable.retain(|release| self.taken_back(release).is_none());
        if !usable.contains(&install) {
            return None;
        }
        let percent = match usable.last() == Some(&install) {
            true => EVERYBODY,
            false => self.share_of(install),
        };
        let everybody_at = match percent {
            EVERYBODY => None,
            _ => everybody_at(install),
        };
        Some(EngineRollout {
            percent,
            everybody_at,
        })
    }

    /// The releases a profile may still need: every one down to the newest that has reached everybody, and the
    /// [`KEPT_RELEASES`] newest that were not taken back.
    pub fn kept<'i>(&self, installs: &'i [EngineInstall]) -> Vec<&'i EngineInstall> {
        let releases = newest_first(installs);
        let usable = |release: &&EngineInstall| self.taken_back(release).is_none();
        let settled = releases
            .iter()
            .position(|release| usable(release) && self.share_of(release) == EVERYBODY);
        let mut spare = KEPT_RELEASES;
        let mut kept = Vec::new();
        for (index, release) in releases.into_iter().enumerate() {
            let to_go_back = usable(&release) && spare > 0;
            if to_go_back {
                spare -= 1;
            }
            if to_go_back || settled.is_none_or(|settled| index <= settled) {
                kept.push(release);
            }
        }
        kept
    }

    fn taken_back(&self, install: &EngineInstall) -> Option<&WithdrawnRelease> {
        entry(&self.withdrawn, &install.version, install.build)
    }

    fn share_of(&self, install: &EngineInstall) -> u8 {
        self.share(install.released_at, install.pace.unwrap_or_default())
    }

    /// The share of the profiles a release has reached by its age. One without a release time was installed before
    /// releases came step by step.
    pub(crate) fn share(&self, released_at: Option<Timestamp>, pace: ReleasePace) -> u8 {
        match (self.pace, released_at) {
            (EnginePace::StepByStep, Some(released)) => share(pace, self.now - released.0),
            _ => EVERYBODY,
        }
    }
}

fn everybody_at(install: &EngineInstall) -> Option<Timestamp> {
    let whole = pace::whole(install.pace.unwrap_or_default());
    let released = install.released_at?;
    released.0.checked_add(whole).map(Timestamp)
}
