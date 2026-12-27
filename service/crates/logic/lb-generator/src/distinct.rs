//! A model that no site takes for a computer of the profiles that are there (ADR 0018). The most common computers come
//! up again and again, so another one is drawn while the last has twins. Every draw is as plausible as the first; when
//! the computers run out, the one with the fewest twins is taken.

use lb_profile_schema::device::look::{Look, Twins};

use crate::generate::Generated;

/// Models drawn, at most.
const DRAWS: usize = 256;

/// The first of the drawn models without twins, or else the one with the fewest.
pub fn distinct<E>(
    mut draw: impl FnMut() -> Result<Generated, E>,
    twins: impl Fn(&Look) -> Twins,
) -> Result<Generated, E> {
    let count = |model: &Generated| twins(&Look::of(&model.device));
    let mut best = draw()?;
    let mut fewest = count(&best);
    for _ in 1..DRAWS {
        if fewest == Twins::default() {
            break;
        }
        let next = draw()?;
        let found = count(&next);
        if found < fewest {
            (best, fewest) = (next, found);
        }
    }
    Ok(best)
}
