//! One session of the client: it connects, tells how it stands, and rests when nobody needs it.

use std::sync::Arc;

use lb_api::methods::tor::status::{TorProblem, TorStage, TorState};
use tokio::sync::watch;
use tokio::time::Instant;

use super::Tor;
use crate::network::{Progress, Trouble};

pub(super) fn trouble(detail: &str) -> Trouble {
    Trouble {
        problem: TorProblem::Other,
        detail: detail.into(),
    }
}

/// The state of a client that got as far as `progress`.
fn state_of(progress: &Progress) -> TorState {
    let stage = match progress.ready {
        true => TorStage::Ready,
        false => TorStage::Connecting,
    };
    let held_up = progress.trouble.clone().filter(|_| !progress.ready);
    TorState {
        stage,
        percent: if progress.ready {
            100
        } else {
            progress.percent.min(99)
        },
        problem: held_up.as_ref().map(|trouble| trouble.problem),
        detail: held_up.map(|trouble| trouble.detail),
    }
}

/// One session of the client: connects it, tells how it stands, and lets it rest when nobody needs it.
pub(super) async fn keep(tor: Arc<Tor>) {
    let mut progress = tor.network.progress();
    let session = async {
        match connect(&tor, &mut progress).await {
            Ok(()) => follow(&tor, &mut progress).await,
            Err(trouble) => trouble,
        }
    };
    let trouble = tokio::select! {
        trouble = session => trouble,
        () = unused(&tor) => return,
    };
    tracing::warn!("{trouble}");
    let state = TorState {
        stage: TorStage::Failed,
        percent: 0,
        problem: Some(trouble.problem),
        detail: Some(trouble.detail),
    };
    tor.close(state, false);
}

/// Resolves when nobody has used the client for a while and it rests.
async fn unused(tor: &Tor) {
    loop {
        tor.idle().await;
        if tor.close(TorState::default(), true) {
            return;
        }
    }
}

/// Tells what becomes of a connected client, until it has been without a connection for too long.
async fn follow(tor: &Tor, progress: &mut watch::Receiver<Progress>) -> Trouble {
    let mut lost: Option<Instant> = None;
    loop {
        let given_up = lost.unwrap_or_else(Instant::now) + tor.limits.patience;
        tokio::select! {
            changed = progress.changed() => {
                if changed.is_err() {
                    return trouble("the client has ended");
                }
                let now = progress.borrow_and_update().clone();
                lost = (!now.ready).then(|| lost.unwrap_or_else(Instant::now));
                let _turn = tor.turn();
                tor.tell(state_of(&now));
            }
            () = tokio::time::sleep_until(given_up), if lost.is_some() => {
                let known = progress.borrow().trouble.clone();
                return known.unwrap_or_else(|| trouble("the connection was lost"));
            }
        }
    }
}

/// Until the client is ready, or does not get any further.
async fn connect(tor: &Tor, progress: &mut watch::Receiver<Progress>) -> Result<(), Trouble> {
    let connecting = tor.network.connect();
    tokio::pin!(connecting);
    let (mut furthest, mut since) = (0, Instant::now());
    loop {
        tokio::select! {
            connected = &mut connecting => {
                connected?;
                let ready = Progress { percent: 100, ready: true, trouble: None };
                let _turn = tor.turn();
                tor.tell(state_of(&ready));
                return Ok(());
            }
            Ok(()) = progress.changed() => {
                let now = progress.borrow_and_update().clone();
                if now.percent > furthest {
                    (furthest, since) = (now.percent, Instant::now());
                }
                let _turn = tor.turn();
                tor.tell(state_of(&Progress { ready: false, ..now }));
            }
            () = tokio::time::sleep_until(since + tor.limits.patience) => {
                let known = progress.borrow().trouble.clone();
                return Err(known.unwrap_or_else(|| trouble("it does not get any further")));
            }
        }
    }
}
