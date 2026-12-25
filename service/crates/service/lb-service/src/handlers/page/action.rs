//! An action of a running profile as an `input.schedule` its engine plays itself: natural by the profile's behaviour
//! (or as the call asks), direct otherwise. The service remembers where the pointer is between the actions.

use lb_api::common::input::Modifier;
use lb_api::common::selectors::{PageId, ProfileSelector};
use lb_api::methods::input::schedule::{InputSchedule, ScheduleParams, ScheduledEvent};
use lb_engine_link::EngineLink;
use lb_humanize::{Preset, Schedule, ScrollDevice};
use lb_profile_schema::ProfileId;

use crate::errors::{ApiResult, from_store};
use crate::runtime::pointers::InputContext;
use crate::service::Service;

/// Most events of one `input.schedule`.
const PART_EVENTS: usize = 10_000;
/// Longest part of an action played in one call, ms: the engine answers when it has played it.
const PART_MS: u32 = 20_000;

/// An action being built.
pub(super) struct Action {
    id: ProfileId,
    link: EngineLink,
    /// The profile's scrolling device.
    pub(super) scroll: ScrollDevice,
    /// The modifier of shortcuts on the profile's system.
    pub(super) command: Modifier,
    /// Played with the timing of a person.
    pub(super) natural: bool,
    pub(super) schedule: Schedule,
}

/// An action of the profile `selector` names, natural when `humanize` or else the profile's behaviour says so.
pub(super) fn begin(
    service: &Service,
    selector: &ProfileSelector,
    humanize: Option<bool>,
) -> ApiResult<Action> {
    let id = service.profiles.resolve(&selector.0).map_err(from_store)?;
    let (profile, state) = service.profiles.get(&id).map_err(from_store)?;
    let mut input = InputContext::of(&profile, &state.resolved);
    let natural = humanize.unwrap_or(input.preset.natural);
    input.preset = Preset {
        natural,
        ..input.preset
    };
    Ok(Action {
        id,
        link: service.runtime.link(&id)?,
        scroll: input.scroll,
        command: input.command,
        natural,
        schedule: service.pointers.begin(&id, &input),
    })
}

impl Action {
    /// Plays the action on the engine and records where the pointer ended.
    pub(super) async fn play(self, service: &Service, page: Option<&PageId>) -> ApiResult<()> {
        let (pointer, rest_ms) = (self.schedule.pointer(), self.schedule.rest_ms());
        let (events, _) = self.schedule.finish();
        let (mut rest, mut played_ms) = (events.as_slice(), 0);
        while !rest.is_empty() {
            let (part, later) = rest.split_at(part_length(rest, played_ms));
            let events = part.iter().map(|event| ScheduledEvent {
                at_ms: event.at_ms - played_ms,
                event: event.event.clone(),
            });
            let params = ScheduleParams {
                profile: ProfileSelector(self.id.0.to_string()),
                page: page.cloned(),
                events: events.collect(),
            };
            self.link.call::<InputSchedule>(&params).await?;
            played_ms = part.last().map_or(played_ms, |event| event.at_ms);
            rest = later;
        }
        service.pointers.end(&self.id, pointer, rest_ms);
        Ok(())
    }
}

/// How many of `events` the next part takes when `played_ms` of the action have been played.
fn part_length(events: &[ScheduledEvent], played_ms: u32) -> usize {
    let end = played_ms.saturating_add(PART_MS);
    let fitting = events.iter().take_while(|event| event.at_ms <= end);
    fitting.take(PART_EVENTS).count().max(1)
}

#[cfg(test)]
mod tests {
    use lb_api::common::input::{InputEvent, TextEvent};

    use super::*;

    fn at(times: &[u32]) -> Vec<ScheduledEvent> {
        let text = || InputEvent::Text(TextEvent { text: "a".into() });
        times
            .iter()
            .map(|at_ms| ScheduledEvent {
                at_ms: *at_ms,
                event: text(),
            })
            .collect()
    }

    #[test]
    fn long_actions_are_played_in_parts() {
        let events = at(&[0, 19_000, 21_000, 90_000]);
        assert_eq!(part_length(&events, 0), 2);
        assert_eq!(part_length(&events[2..], 19_000), 1);
        assert_eq!(
            part_length(&events[3..], 21_000),
            1,
            "a long pause is played too"
        );
        assert_eq!(part_length(&at(&vec![5; 10_050]), 0), PART_EVENTS);
    }
}
