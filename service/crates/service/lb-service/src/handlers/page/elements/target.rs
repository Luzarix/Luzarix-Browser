//! The element an action names: found, waited for, scrolled into view with the wheel and brought under the pointer the
//! way a person does it — the page sees input and nothing else.

use std::sync::Arc;
use std::time::Duration;

use lb_api::common::input::{Modifier, MouseButton};
use lb_api::common::selectors::{ElementLocator, ElementTarget, PageId};
use lb_api::{ErrorKind, ErrorObject};
use lb_control::element::{ElementLocate, Located};
use lb_humanize::Point;
use lb_tracer_model::geometry::Rect;
use tokio::time::{Instant, sleep};

use super::spot::{holds, on_spot, room_around};
use super::standing::{Need, Standing, in_viewport, standing, view_of};
use crate::errors::{ApiResult, error};
use crate::handlers::page::action::{self, Action};
use crate::handlers::page::forward::call;
use crate::service::Service;

/// Time an element has to become actionable when the call does not say.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);
/// Time between two looks at an element that is not ready.
const LOOK_AGAIN: Duration = Duration::from_millis(50);
/// Most scrolls of one action (an endless feed has no end).
const MOST_SCROLLS: usize = 200;
/// Most times the pointer follows an element that moves away from it.
const MOST_MOVES: usize = 12;
/// Where in the view the pointer scrolls, one place after another while scrolling has no effect: something else there
/// may take the wheel.
const WHEEL_PLACES: [(f64, f64); 4] = [(0.5, 0.5), (0.25, 0.3), (0.8, 0.65), (0.06, 0.5)];

/// The element of one call.
pub(super) struct Target {
    pub(super) service: Arc<Service>,
    pub(super) named: ElementTarget,
    timeout: Duration,
    humanize: Option<bool>,
}

/// `not_actionable`: the element is `why`.
pub(super) fn not_actionable(why: &str) -> ErrorObject {
    error(ErrorKind::NotActionable, format!("the element is {why}"))
}

impl Target {
    pub(super) fn new(service: Arc<Service>, named: ElementTarget) -> Target {
        Target {
            service,
            named,
            timeout: DEFAULT_TIMEOUT,
            humanize: None,
        }
    }

    /// The same, waiting `timeout_ms` for the element when the call says so.
    pub(super) fn within(mut self, timeout_ms: Option<u32>) -> Target {
        if let Some(ms) = timeout_ms {
            self.timeout = Duration::from_millis(ms.into());
        }
        self
    }

    /// The same, natural or direct as the call asks.
    pub(super) fn humanized(mut self, humanize: Option<bool>) -> Target {
        self.humanize = humanize;
        self
    }

    pub(super) fn page(&self) -> Option<&PageId> {
        self.named.page.as_ref()
    }

    /// An action of the element's profile.
    pub(super) fn begin(&self) -> ApiResult<Action> {
        action::begin(&self.service, &self.named.profile, self.humanize)
    }

    /// Plays `action` on the element's page.
    pub(super) async fn play(&self, action: Action) -> ApiResult<()> {
        action.play(&self.service, self.page()).await
    }

    /// Where the element is now.
    pub(super) async fn locate(&self) -> ApiResult<Located> {
        call::<ElementLocate>(&self.service, &self.named).await
    }

    /// The element as soon as it stands ready for `need`, scrolled to when it is out of view.
    pub(super) async fn reach(&self, need: Need) -> ApiResult<Located> {
        self.reach_from(need, None).await
    }

    /// The same for an element last seen at `last_place`: where it still is there, one look is enough.
    async fn reach_from(&self, need: Need, mut last_place: Option<Rect>) -> ApiResult<Located> {
        let mut deadline = Instant::now() + self.timeout;
        let mut scrolls = Scrolls::default();
        loop {
            let problem = match self.locate().await {
                Ok(found) => {
                    let place = found.node.geometry.as_ref().map(|g| g.viewport);
                    let still = place == last_place;
                    last_place = place;
                    match standing(&found, need) {
                        Standing::Ready if still || need != Need::View => return Ok(found),
                        Standing::Away { x, y } if still => {
                            if !scrolls.useful(place) {
                                return out_of_view(found, need);
                            }
                            self.scroll(&found, (x, y), scrolls.without_effect).await?;
                            deadline = Instant::now() + self.timeout;
                            continue;
                        }
                        Standing::Blocked(why) => not_actionable(why),
                        Standing::Ready | Standing::Away { .. } => not_actionable("moving"),
                    }
                }
                Err(problem) if self.may_appear(&problem) => problem,
                Err(problem) => return Err(problem),
            };
            if Instant::now() >= deadline {
                return Err(problem);
            }
            sleep(LOOK_AGAIN).await;
        }
    }

    /// A query may find the element later; a reference to a node that is gone never does.
    fn may_appear(&self, problem: &ErrorObject) -> bool {
        problem.data.kind == ErrorKind::NotFound
            && matches!(self.named.element, ElementLocator::Query(_))
    }

    /// Turns the wheel over the element's view, at most three views at a time (a page may load more on the way).
    async fn scroll(&self, found: &Located, by: (f64, f64), attempt: usize) -> ApiResult<()> {
        let mut action = self.begin()?;
        let view = view_of(found);
        if attempt > 0 || !holds(view, action.schedule.pointer()) {
            let (x, y) = WHEEL_PLACES[attempt % WHEEL_PLACES.len()];
            let (width, height) = (view.width * 0.1, view.height * 0.1);
            let left = view.x + view.width * x - width / 2.0;
            let top = view.y + view.height * y - height / 2.0;
            let place = action.schedule.aim(left, top, width, height);
            action.schedule.move_to(place, 200.0);
            action.schedule.pause(150.0);
        }
        let step = |distance: f64, size: f64| distance.clamp(-3.0 * size, 3.0 * size);
        if by.1 != 0.0 {
            action
                .schedule
                .scroll(step(by.1, view.height), action.scroll);
        } else {
            action
                .schedule
                .scroll_sideways(step(by.0, view.width), action.scroll);
        }
        self.play(action).await
    }

    /// Brings the pointer onto the element; when the element moves meanwhile, the pointer follows.
    pub(super) async fn point_at(&self, need: Need) -> ApiResult<Located> {
        let mut last_place = None;
        for _ in 0..MOST_MOVES {
            let found = self.reach_from(need, last_place).await?;
            last_place = found.node.geometry.as_ref().map(|g| g.viewport);
            let Some(press) = found.press else {
                return Err(not_actionable("hidden"));
            };
            let mut action = self.begin()?;
            if on_spot(press, action.schedule.pointer()) {
                return Ok(found);
            }
            let area = press.area;
            let place = if area.width > 0.0 && area.height > 0.0 {
                action.schedule.aim(area.x, area.y, area.width, area.height)
            } else {
                Point::at(press.x, press.y)
            };
            let width = (area.width.min(area.height) * 2.0).max(4.0);
            action.schedule.move_to(place, width);
            self.play(action).await?;
        }
        Err(not_actionable("moving"))
    }

    /// Brings the pointer onto the element; returns the click on it, not played yet, for more to be added. The look at
    /// the element between the two takes as long as the page is busy: the hand moves again before a late press.
    pub(super) async fn click(
        &self,
        need: Need,
        button: MouseButton,
        count: u8,
        modifiers: &[Modifier],
    ) -> ApiResult<(Located, Action)> {
        let found = self.point_at(need).await?;
        let mut action = self.begin()?;
        let at = action.schedule.pointer();
        let room = found.press.map_or(0.0, |press| room_around(press.area, at));
        action.schedule.click_here(room, button, count, modifiers);
        Ok((found, action))
    }
}

/// Scrolls of one action, and how many of the last ones changed nothing.
#[derive(Default)]
struct Scrolls {
    count: usize,
    without_effect: usize,
    before: Option<Option<Rect>>,
}

impl Scrolls {
    /// Counts one more scroll of an element at `place`; `false` when another one is of no use.
    fn useful(&mut self, place: Option<Rect>) -> bool {
        self.count += 1;
        if self.before.replace(place) == Some(place) {
            self.without_effect += 1;
        } else {
            self.without_effect = 0;
        }
        self.without_effect < WHEEL_PLACES.len() && self.count <= MOST_SCROLLS
    }
}

/// Scrolling cannot bring the element further: what is seen of it is enough for a view, not for a press.
fn out_of_view(found: Located, need: Need) -> ApiResult<Located> {
    let place = found.node.geometry.as_ref().map(|g| g.viewport);
    let seen = place.and_then(|place| in_viewport(place, &found));
    if need == Need::View && seen.is_some() {
        return Ok(found);
    }
    Err(not_actionable(
        "out of view, and scrolling does not bring it",
    ))
}
