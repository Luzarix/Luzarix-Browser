//! The program's client of the Tor network: connected while a profile needs it, at rest otherwise.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use lb_api::methods::tor::countries::TorCountryList;
use lb_api::methods::tor::status::{TorProblem, TorStage, TorState};
use tokio::sync::watch;

use self::session::{keep, trouble};
use crate::countries;
use crate::network::{Network, Trouble};
use crate::way::{Place, TorWay};

mod session;

/// How long things are waited for.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// A connection that gets no further for this long is given up.
    pub patience: Duration,
    /// How long the client stays connected after its last user.
    pub linger: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            patience: Duration::from_secs(90),
            linger: Duration::from_secs(60),
        }
    }
}

/// The client.
#[derive(Debug)]
pub struct Tor {
    network: Arc<dyn Network>,
    limits: Limits,
    /// Changed only while `turn` is held.
    state: watch::Sender<TorState>,
    users: watch::Sender<usize>,
    turn: Mutex<()>,
}

/// A user of the client: it stays connected while there is one.
#[derive(Debug)]
pub struct Use(Arc<Tor>);

impl Tor {
    /// A client of `network`; nothing happens before somebody needs it.
    pub fn of(network: Arc<dyn Network>, limits: Limits) -> Arc<Tor> {
        Arc::new(Tor {
            network,
            limits,
            state: watch::Sender::default(),
            users: watch::Sender::default(),
            turn: Mutex::default(),
        })
    }

    /// Where the connection stands.
    pub fn state(&self) -> TorState {
        self.state.borrow().clone()
    }

    /// The same, and what becomes of it.
    pub fn states(&self) -> watch::Receiver<TorState> {
        self.state.subscribe()
    }

    /// The countries with exits, as far as they are known.
    pub fn countries(&self) -> TorCountryList {
        self.network.countries().unwrap_or_else(countries::brought)
    }

    /// One more user.
    pub fn join(self: &Arc<Self>) -> Use {
        let _turn = self.turn();
        self.users.send_modify(|users| *users += 1);
        Use(self.clone())
    }

    /// A way for one run of a profile, with its exit in `place`.
    pub fn way(self: &Arc<Self>, place: Place) -> TorWay {
        TorWay::through(self.join(), place)
    }

    pub(crate) fn network(&self) -> &Arc<dyn Network> {
        &self.network
    }

    fn turn(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&self, state: TorState) {
        self.state.send_if_modified(|told| {
            let differs = *told != state;
            *told = state;
            differs
        });
    }

    /// Connects, unless it is connected or about to be.
    fn begin(self: &Arc<Self>) {
        let _turn = self.turn();
        if matches!(self.state().stage, TorStage::Connecting | TorStage::Ready) {
            return;
        }
        self.tell(TorState {
            stage: TorStage::Connecting,
            ..TorState::default()
        });
        tokio::spawn(keep(self.clone()));
    }

    /// Lets the client rest with `state`; with `unused`, only while nobody uses it.
    fn close(&self, state: TorState, unused: bool) -> bool {
        let _turn = self.turn();
        if unused && *self.users.borrow() > 0 {
            return false;
        }
        self.network.rest();
        self.tell(state);
        true
    }

    /// Nobody has used the client for a while.
    async fn idle(&self) {
        let mut users = self.users.subscribe();
        loop {
            let _ = users.wait_for(|users| *users == 0).await;
            let used = users.wait_for(|users| *users > 0);
            if tokio::time::timeout(self.limits.linger, used)
                .await
                .is_err()
            {
                return;
            }
        }
    }
}

impl Use {
    /// Resolves when circuits can be built; connects when nobody has. An error when it was given up: the next call tries
    /// again.
    pub async fn ready(&self) -> Result<(), Trouble> {
        self.0.begin();
        let mut states = self.0.states();
        loop {
            let state = states.borrow_and_update().clone();
            match state.stage {
                TorStage::Ready => return Ok(()),
                TorStage::Failed => {
                    return Err(Trouble {
                        problem: state.problem.unwrap_or(TorProblem::Other),
                        detail: state.detail.unwrap_or_default(),
                    });
                }
                TorStage::Off | TorStage::Connecting => {}
            }
            if states.changed().await.is_err() {
                return Err(trouble("the program is ending"));
            }
        }
    }

    pub(crate) fn client(&self) -> &Arc<Tor> {
        &self.0
    }
}

impl Drop for Use {
    fn drop(&mut self) {
        let _turn = self.0.turn();
        self.0.users.send_modify(|users| *users -= 1);
    }
}
