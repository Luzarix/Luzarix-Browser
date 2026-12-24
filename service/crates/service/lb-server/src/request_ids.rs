//! Answers of operations with a `request_id`: a retry of the same id is answered from here, once executed.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::Value;

/// How many request ids are remembered.
pub const CAPACITY: usize = 256;
/// How long an answer is remembered.
pub const LIFETIME: Duration = Duration::from_secs(600);

/// A request id and whether a network client gave it. The two kinds of clients share nothing: a network client that
/// guesses an id of a program on this computer does not get its answer (the token, for example).
type Key = (bool, String);

/// Answers by id, and the ids from oldest to newest.
type Answers = (HashMap<Key, (Instant, Value)>, VecDeque<Key>);

/// Remembered answers (the `result` or `error` member) by request id.
#[derive(Debug, Default)]
pub struct RequestCache {
    inner: Mutex<Answers>,
}

impl RequestCache {
    /// The remembered answer of `id`, when it is still fresh.
    pub fn get(&self, network: bool, id: &str) -> Option<Value> {
        let guard = self.inner.lock().ok()?;
        let (at, outcome) = guard.0.get(&(network, id.to_string()))?;
        (at.elapsed() < LIFETIME).then(|| outcome.clone())
    }

    /// Remembers the answer of `id`; the oldest id is forgotten beyond [`CAPACITY`].
    pub fn put(&self, network: bool, id: &str, outcome: Value) {
        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        let (answers, order) = &mut *guard;
        let key: Key = (network, id.to_string());
        if answers
            .insert(key.clone(), (Instant::now(), outcome))
            .is_none()
        {
            order.push_back(key);
        }
        while order.len() > CAPACITY {
            if let Some(oldest) = order.pop_front() {
                answers.remove(&oldest);
            }
        }
    }
}
