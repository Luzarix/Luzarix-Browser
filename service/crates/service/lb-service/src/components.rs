//! What the loops of Google's components share ([`crate::widevine`], [`crate::translation_models`],
//! [`crate::trust_tokens`], [`crate::default_extension`]): how often they ask Google's update server, what the request
//! says about this computer, and how a start waits for a component that is not there yet ([`Rounds`]).

use std::path::{Path, PathBuf};
use std::time::Duration;

use lb_engine_store::component::Requester;
use lb_profile_schema::locale::LanguageTag;
use tokio::sync::{Notify, watch};

use crate::service::Service;

/// How often the service asks Google for a newer version.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// How often a loop looks whether a check is due.
pub(crate) const TICK: Duration = Duration::from_secs(60 * 60);

/// The request names the Chrome version of the newest installed engine, or of the one `LB_ENGINE_EXECUTABLE` names
/// (no engine yet: nothing to ask for).
pub(crate) fn requester(service: &Service) -> Option<Requester> {
    let named = std::env::var_os(lb_engine_store::EXECUTABLE_OVERRIDE).and_then(|executable| {
        let folder = PathBuf::from(executable).parent()?.to_path_buf();
        lb_engine_store::install::dev_version(&folder)
    });
    let chrome_version = service
        .runtime
        .engines
        .installs()
        .first()
        .map(|install| install.version.clone())
        .or(named)?
        .0;
    Some(Requester {
        chrome_version,
        os_build: lb_platform::host::os_build(),
    })
}

/// An engine was installed: what its profiles need is fetched now, before the first of them waits for it.
pub(crate) fn engine_installed(service: &Service) {
    service.widevine.wake();
    service.default_extension.wake();
    service.trust_tokens.wake();
    service.own_gpu.wake();
}

/// Before a host starts: what is there of the components no start waits for.
pub(crate) fn give_to_host(service: &Service, host_data: &Path, languages: &[LanguageTag]) {
    crate::translation_models::prepare_host(service, host_data, languages);
    crate::trust_tokens::prepare_host(service, host_data);
}

/// What a loop has done so far.
#[derive(Debug, Clone, Copy, Default)]
struct Progress {
    /// The loop runs (it does in `lbd`; without it nobody would answer a wait).
    runs: bool,
    /// Rounds done.
    rounds: u64,
    /// The last round asked Google and got no answer or no package.
    failed: bool,
}

/// The rounds of a component's loop. The first one comes a minute after the service's start, at once where the component
/// is missing (its loop wakes itself), the next ones every hour or when somebody wakes the loop.
#[derive(Debug, Default)]
pub(crate) struct Rounds {
    wake: Notify,
    progress: watch::Sender<Progress>,
}

impl Rounds {
    /// Runs the next round now.
    pub(crate) fn wake(&self) {
        self.wake.notify_one();
    }

    /// Has the component `name` fetched now and waits for the end of that try, `patience` at most. After a failed one
    /// nobody waits: the loop tries again by itself, and a computer without a way to Google must not hold up every
    /// start.
    pub(crate) async fn fetch_now(&self, name: &str, patience: Duration) {
        let mut progress = self.progress.subscribe();
        let before = *progress.borrow_and_update();
        if !before.runs || before.failed {
            return;
        }
        self.wake();
        let next = progress.wait_for(|now| now.rounds > before.rounds);
        if tokio::time::timeout(patience, next).await.is_err() {
            tracing::warn!(name, "still on its way: this start goes without it");
        }
    }

    /// The loop; `round` returns whether nothing went wrong.
    pub(crate) async fn run<R: Future<Output = bool>>(&self, round: impl Fn() -> R) {
        self.progress.send_modify(|now| now.runs = true);
        let mut pause = crate::updates::FIRST_CHECK;
        loop {
            let _ = tokio::time::timeout(pause, self.wake.notified()).await;
            let answered = round().await;
            self.done(!answered);
            pause = TICK;
        }
    }

    fn done(&self, failed: bool) {
        self.progress.send_modify(|now| {
            now.rounds += 1;
            now.failed = failed;
        });
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    const PATIENCE: Duration = Duration::from_secs(20);

    #[tokio::test(start_paused = true)]
    async fn a_start_waits_for_the_round_it_asked_for() {
        let rounds = Arc::new(Rounds::default());
        rounds.progress.send_modify(|now| now.runs = true);
        let start = tokio::spawn({
            let rounds = rounds.clone();
            async move { rounds.fetch_now("Widevine", PATIENCE).await }
        });
        rounds.wake.notified().await;
        assert!(!start.is_finished(), "the module is on its way");
        rounds.done(false);
        start.await.expect("the start goes on");
    }

    #[tokio::test(start_paused = true)]
    async fn nobody_waits_without_a_loop_after_a_failure_or_too_long() {
        let rounds = Rounds::default();
        let start = tokio::time::Instant::now();
        rounds.fetch_now("Widevine", PATIENCE).await;
        rounds.progress.send_modify(|now| now.runs = true);
        rounds.done(true);
        rounds.fetch_now("Widevine", PATIENCE).await;
        assert_eq!(start.elapsed(), Duration::ZERO);
        rounds.done(false);
        rounds.fetch_now("Widevine", PATIENCE).await;
        assert_eq!(start.elapsed(), PATIENCE);
    }
}
