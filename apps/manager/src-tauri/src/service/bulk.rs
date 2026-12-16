//! Bulk actions: one call per profile, several at a time, each with its own outcome (one failure never stops the
//! others; the window lists what failed and why). A long one reports its progress and can be cancelled: items not
//! begun yet end as `cancelled`.

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use super::ServiceLink;
use crate::error::{AppError, AppResult};

/// Calls in flight at once.
pub const PARALLEL: usize = 16;
/// Kind of the error of an item that was cancelled before it began.
pub const CANCELLED: &str = "cancelled";
/// Least time between two progress reports.
const REPORT_EVERY: Duration = Duration::from_millis(100);

/// What happened to one item of a bulk action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Outcome {
    /// The item: a profile id, or the name of a profile being created.
    pub id: String,
    /// Why it failed; absent when it worked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<AppError>,
}

/// How far a bulk action is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// Items finished, failed ones included.
    pub done: usize,
    /// Items that failed.
    pub failed: usize,
    /// The last report of the action.
    pub finished: bool,
}

/// Who follows a bulk action: a cancel switch and a progress report.
pub struct Watch {
    /// Set: items not begun yet are skipped.
    pub cancel: Arc<AtomicBool>,
    /// Called at most every 100 ms, and once at the end.
    pub report: Option<Box<dyn Fn(Counts) + Send + Sync>>,
}

impl Watch {
    /// Nobody follows: no reports, no cancel.
    pub fn quiet() -> Watch {
        Watch {
            cancel: Arc::default(),
            report: None,
        }
    }

    fn send(&self, counts: Counts) {
        if let Some(report) = &self.report {
            report(counts);
        }
    }
}

fn cancelled() -> AppError {
    AppError {
        kind: CANCELLED.into(),
        message: "cancelled".into(),
        detail: None,
    }
}

/// Runs `action` for every item, at most [`PARALLEL`] at a time; the outcomes come back in the order of `items`.
pub async fn each<F, Fut>(
    link: &ServiceLink,
    items: Vec<String>,
    watch: Watch,
    action: F,
) -> Vec<Outcome>
where
    F: Fn(ServiceLink, String) -> Fut,
    Fut: Future<Output = AppResult<()>> + Send + 'static,
{
    let slots = Arc::new(Semaphore::new(PARALLEL));
    let mut tasks = JoinSet::new();
    for (index, id) in items.into_iter().enumerate() {
        let work = action(link.clone(), id.clone());
        let slots = slots.clone();
        let cancel = watch.cancel.clone();
        tasks.spawn(async move {
            let _slot = slots.acquire_owned().await;
            let error = if cancel.load(Ordering::Relaxed) {
                Some(cancelled())
            } else {
                work.await.err()
            };
            (index, Outcome { id, error })
        });
    }
    collect(tasks, &watch).await
}

async fn collect(mut tasks: JoinSet<(usize, Outcome)>, watch: &Watch) -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    let mut counts = Counts {
        done: 0,
        failed: 0,
        finished: false,
    };
    let mut reported = Instant::now();
    while let Some(joined) = tasks.join_next().await {
        let Ok((index, outcome)) = joined else {
            continue;
        };
        counts.done += 1;
        counts.failed += usize::from(outcome.error.is_some());
        outcomes.push((index, outcome));
        if reported.elapsed() >= REPORT_EVERY {
            watch.send(counts);
            reported = Instant::now();
        }
    }
    watch.send(Counts {
        finished: true,
        ..counts
    });
    outcomes.sort_by_key(|(index, _)| *index);
    outcomes.into_iter().map(|(_, outcome)| outcome).collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    fn failure(id: &str) -> AppError {
        AppError {
            kind: "not_found".into(),
            message: format!("no profile {id}"),
            detail: None,
        }
    }

    fn numbers(count: u32) -> Vec<String> {
        (0..count).map(|n| n.to_string()).collect()
    }

    #[tokio::test]
    async fn every_item_gets_its_outcome_in_order() {
        let outcomes = each(
            &ServiceLink::default(),
            numbers(50),
            Watch::quiet(),
            |_, id| async move {
                let number: u32 = id.parse().unwrap_or(0);
                tokio::time::sleep(Duration::from_millis(u64::from(50 - number))).await;
                if number.is_multiple_of(7) {
                    Err(failure(&id))
                } else {
                    Ok(())
                }
            },
        )
        .await;
        assert_eq!(outcomes.len(), 50);
        assert!(
            outcomes
                .iter()
                .enumerate()
                .all(|(n, o)| o.id == n.to_string())
        );
        assert_eq!(outcomes.iter().filter(|o| o.error.is_some()).count(), 8);
    }

    #[tokio::test]
    async fn a_cancelled_action_skips_what_has_not_begun() {
        let cancel = Arc::new(AtomicBool::new(false));
        let last = Arc::new(Mutex::new(None));
        let seen = last.clone();
        let watch = Watch {
            cancel: cancel.clone(),
            report: Some(Box::new(move |counts| {
                *seen.lock().expect("lock") = Some(counts)
            })),
        };
        let outcomes = each(&ServiceLink::default(), numbers(200), watch, move |_, _| {
            let cancel = cancel.clone();
            async move {
                tokio::time::sleep(Duration::from_millis(20)).await;
                cancel.store(true, Ordering::Relaxed);
                Ok(())
            }
        })
        .await;
        let skipped = outcomes
            .iter()
            .filter(|o| o.error.as_ref().is_some_and(|e| e.kind == CANCELLED));
        assert!(skipped.count() >= 200 - 2 * PARALLEL);
        let last = *last.lock().expect("lock");
        assert_eq!(last.map(|c| (c.done, c.finished)), Some((200, true)));
    }
}
