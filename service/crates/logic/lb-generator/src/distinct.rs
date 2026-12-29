//! A model that no site takes for a computer of the profiles that are there (ADR 0018). The most common computers come
//! up again and again, so another one is drawn while the last has twins. Every draw is as plausible as the first; when
//! the computers run out, the one with the fewest twins is taken. Among equals the one this computer's monitor shows
//! best comes first; smaller and larger screens are for when those run out (ADR 0022).

use lb_profile_schema::device::look::{Look, Twins};

use crate::generate::Generated;
use crate::steps::monitor::Showing;

/// Models drawn, at most.
const DRAWS: usize = 512;
/// Models drawn for one that the monitor shows whole, too; after them any without twins is good enough.
const PATIENT_DRAWS: usize = 128;

/// The first of the drawn models without twins that the monitor shows whole, or else the nearest to it.
pub fn distinct<E>(
    mut draw: impl FnMut() -> Result<Generated, E>,
    twins: impl Fn(&Look) -> Twins,
) -> Result<Generated, E> {
    let rank = |model: &Generated| (twins(&Look::of(&model.device)), model.showing);
    let mut best = draw()?;
    let mut lowest = rank(&best);
    for drawn in 1..DRAWS {
        let (twins, showing) = lowest;
        let good = showing == Showing::Whole || drawn >= PATIENT_DRAWS;
        if twins == Twins::default() && good {
            break;
        }
        let next = draw()?;
        let found = rank(&next);
        if found < lowest {
            (best, lowest) = (next, found);
        }
    }
    Ok(best)
}
