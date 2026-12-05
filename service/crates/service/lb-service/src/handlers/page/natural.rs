//! Pointer, text and wheel input of profiles with natural behaviour (plan §8): the action becomes a schedule of
//! `lb-humanize` — a natural path before every click, typing rhythm, wheel notches or trackpad inertia — that the
//! engine plays itself (`input.schedule`). Direct behaviour, `raw` and `humanize: false` pass the call on unchanged.
//! The service remembers where each profile's pointer is.

use std::sync::Arc;

use lb_api::common::input::{DeltaMode, MouseAction};
use lb_api::common::selectors::{PageId, ProfileSelector};
use lb_api::methods::input::mouse::{InputMouse, MouseParams};
use lb_api::methods::input::move_to::{InputMoveTo, MoveToParams};
use lb_api::methods::input::schedule::{InputSchedule, ScheduleParams, ScheduledEvent};
use lb_api::methods::input::text::{InputText, TextParams};
use lb_api::methods::input::wheel::{InputWheel, WheelParams};
use lb_engine_link::EngineLink;
use lb_humanize::{Point, Preset, Schedule, ScrollDevice};
use lb_profile_schema::ProfileId;
use lb_rpc::Empty;
use lb_server::MethodTable;

use super::forward::call;
use crate::errors::{ApiResult, from_store};
use crate::runtime::pointers::InputContext;
use crate::service::Service;

/// Width of a target the call does not describe, CSS px (a button, a link).
const TARGET_WIDTH: f64 = 24.0;
/// Most events of one `input.schedule`.
const SCHEDULE_LIMIT: usize = 10_000;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let s = service.clone();
    table.register::<InputMoveTo, _, _>(move |_, params| {
        let s = s.clone();
        async move { move_to(&s, params).await }
    });
    let s = service.clone();
    table.register::<InputMouse, _, _>(move |_, params| {
        let s = s.clone();
        async move { mouse(&s, params).await }
    });
    let s = service.clone();
    table.register::<InputText, _, _>(move |_, params| {
        let s = s.clone();
        async move { text(&s, params).await }
    });
    let s = service.clone();
    table.register::<InputWheel, _, _>(move |_, params| {
        let s = s.clone();
        async move { wheel(&s, params).await }
    });
}

/// A natural action of one profile, being built.
struct Action {
    id: ProfileId,
    link: EngineLink,
    scroll: ScrollDevice,
    schedule: Schedule,
}

/// The natural action of the profile `selector` names; `None` when its behaviour or `humanize` asks for direct input.
async fn begin(
    service: &Service,
    selector: &ProfileSelector,
    humanize: Option<bool>,
) -> ApiResult<Option<Action>> {
    let id = service.profiles.resolve(&selector.0).map_err(from_store)?;
    let (profile, _) = service.profiles.get(&id).map_err(from_store)?;
    let mut input = InputContext::of(&profile);
    if !humanize.unwrap_or(input.preset.natural) {
        return Ok(None);
    }
    input.preset = Preset {
        natural: true,
        ..input.preset
    };
    let link = service.runtime.link(&id)?;
    let schedule = service.pointers.begin(&id, &input);
    Ok(Some(Action {
        id,
        link,
        scroll: input.scroll,
        schedule,
    }))
}

/// Plays the schedule on the engine, in parts of at most 10 000 events, and records where the pointer ended.
async fn finish(service: &Service, action: Action, page: Option<PageId>) -> ApiResult<Empty> {
    let pointer = action.schedule.pointer();
    let (events, _) = action.schedule.finish();
    for part in events.chunks(SCHEDULE_LIMIT) {
        let start = part.first().map_or(0, |event| event.at_ms);
        let events = part
            .iter()
            .map(|event| ScheduledEvent {
                at_ms: event.at_ms - start,
                event: event.event.clone(),
            })
            .collect();
        let params = ScheduleParams {
            profile: ProfileSelector(action.id.0.to_string()),
            page: page.clone(),
            events,
        };
        action.link.call::<InputSchedule>(&params).await?;
    }
    service.pointers.end(&action.id, pointer);
    Ok(Empty {})
}

/// Records where direct input left the pointer.
fn remember(service: &Service, selector: &ProfileSelector, x: f64, y: f64) {
    if let Ok(id) = service.profiles.resolve(&selector.0) {
        service.pointers.end(&id, Point::at(x, y));
    }
}

async fn move_to(service: &Service, params: MoveToParams) -> ApiResult<Empty> {
    let Some(mut action) = begin(service, &params.profile, params.humanize).await? else {
        remember(service, &params.profile, params.x, params.y);
        return call::<InputMoveTo>(service, &params).await;
    };
    action
        .schedule
        .move_to(Point::at(params.x, params.y), TARGET_WIDTH);
    finish(service, action, params.page).await
}

async fn mouse(service: &Service, params: MouseParams) -> ApiResult<Empty> {
    let humanize = if params.raw { Some(false) } else { None };
    let (at, event) = (Point::at(params.event.x, params.event.y), &params.event);
    let Some(mut action) = begin(service, &params.profile, humanize).await? else {
        remember(service, &params.profile, at.x, at.y);
        return call::<InputMouse>(service, &params).await;
    };
    match event.action {
        MouseAction::Move => action.schedule.move_to(at, TARGET_WIDTH),
        MouseAction::Click => {
            let (button, count) = (event.button, event.click_count);
            action
                .schedule
                .click(at, TARGET_WIDTH, button, count, false, &event.modifiers);
        }
        MouseAction::Down | MouseAction::Up => {
            // A press or release alone: the natural move first, then the event itself where the pointer is.
            action.schedule.move_to(at, TARGET_WIDTH);
            finish(service, action, params.page.clone()).await?;
            return call::<InputMouse>(
                service,
                &MouseParams {
                    raw: true,
                    ..params
                },
            )
            .await;
        }
    }
    finish(service, action, params.page).await
}

async fn text(service: &Service, params: TextParams) -> ApiResult<Empty> {
    let Some(mut action) = begin(service, &params.profile, params.humanize).await? else {
        return call::<InputText>(service, &params).await;
    };
    action.schedule.type_text(&params.text, false);
    finish(service, action, params.page).await
}

async fn wheel(service: &Service, params: WheelParams) -> ApiResult<Empty> {
    let event = &params.event;
    // Natural scrolling covers vertical pixel deltas; anything else goes as asked.
    let vertical = event.delta_mode == DeltaMode::Pixel && event.delta_x == 0.0;
    let humanize = if vertical { None } else { Some(false) };
    let Some(mut action) = begin(service, &params.profile, humanize).await? else {
        return call::<InputWheel>(service, &params).await;
    };
    let (at, delta) = (Point::at(event.x, event.y), event.delta_y);
    action.schedule.move_to(at, TARGET_WIDTH * 4.0);
    let device = action.scroll;
    action.schedule.scroll(delta, device);
    finish(service, action, params.page).await
}
