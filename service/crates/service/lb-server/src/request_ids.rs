//! Answers of operations with a `request_id`: a retry of the same id is answered from here, once executed.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::Value;

/// How many request ids are remembered.
pub const CAPACITY: usize = 256;
/// How long an answer is remembered.
pub const LIFETIME: Duration = Duration::from_secs(600);

/// Answers by id, and the ids from oldest to newest.
type Answers = (HashMap<String, (Instant, Value)>, VecDeque<String>);

/// Remembered answers (the `result` or `error` member) by request id.
#[derive(Debug, Default)]
pub struct RequestCache {
    inner: Mutex<Answers>,
}

impl RequestCache {
    /// The remembered answer of `id`, when it is still fresh.
    pub fn get(&self, id: &str) -> Option<Value> {
        let guard = self.inner.lock().ok()?;
        let (at, outcome) = guard.0.get(id)?;
        (at.elapsed() < LIFETIME).then(|| outcome.clone())
    }

    /// Remembers the answer of `id`; the oldest id is forgotten beyond [`CAPACITY`].
    pub fn put(&self, id: &str, outcome: Value) {
        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        let (answers, order) = &mut *guard;
        if answers
            .insert(id.to_string(), (Instant::now(), outcome))
            .is_none()
        {
            order.push_back(id.to_string());
        }
        while order.len() > CAPACITY {
            if let Some(oldest) = order.pop_front() {
                answers.remove(&oldest);
            }
        }
    }
}
