//! The calls of a connection that wait for their answers: matched by id, and ended all together with the connection.
//!
//! Whether the other side is gone is kept under the same lock as the calls: a call either is there when the connection
//! ends and fails with it, or finds it ended. None is left waiting for an answer nobody can give.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::oneshot;

/// The other side of the connection is gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gone;

impl std::fmt::Display for Gone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the connection is closed")
    }
}

impl std::error::Error for Gone {}

#[derive(Debug)]
struct State<T> {
    calls: HashMap<i64, oneshot::Sender<T>>,
    gone: bool,
}

/// The calls that wait on one connection; clones share them.
#[derive(Debug)]
pub struct Waiting<T>(Arc<Mutex<State<T>>>);

impl<T> Clone for Waiting<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Default for Waiting<T> {
    fn default() -> Self {
        let calls = HashMap::new();
        Self(Arc::new(Mutex::new(State { calls, gone: false })))
    }
}

impl<T> Waiting<T> {
    fn state(&self) -> MutexGuard<'_, State<T>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the connection has ended.
    pub fn ended(&self) -> bool {
        self.state().gone
    }

    /// Adds call `id`. It is taken off the list when the returned value is dropped, answered or not.
    pub fn add(&self, id: i64) -> Result<Call<T>, Gone> {
        let mut state = self.state();
        if state.gone {
            return Err(Gone);
        }
        let (sender, answer) = oneshot::channel();
        state.calls.insert(id, sender);
        Ok(Call {
            id,
            waiting: self.clone(),
            answer,
        })
    }

    /// Gives call `id` its answer; one that waits no more is passed over.
    pub fn answer(&self, id: i64, answer: T) {
        let sender = self.state().calls.remove(&id);
        if let Some(sender) = sender {
            let _ = sender.send(answer);
        }
    }

    /// The connection has ended: every call that waits fails, and so does every later one.
    pub fn end(&self) {
        let mut state = self.state();
        state.gone = true;
        state.calls.clear();
    }
}

/// A call that waits for its answer.
#[derive(Debug)]
pub struct Call<T> {
    id: i64,
    waiting: Waiting<T>,
    answer: oneshot::Receiver<T>,
}

impl<T> Call<T> {
    /// The answer, as soon as there is one.
    pub async fn answer(mut self) -> Result<T, Gone> {
        (&mut self.answer).await.map_err(|_| Gone)
    }
}

impl<T> Drop for Call<T> {
    fn drop(&mut self) {
        self.waiting.state().calls.remove(&self.id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_call_leaves_the_list_however_it_ends() {
        let waiting = Waiting::default();
        let answered = waiting.add(1).expect("open");
        let given_up = waiting.add(2).expect("open");
        waiting.answer(1, 5);
        assert_eq!(answered.answer().await, Ok(5));
        assert_eq!(waiting.state().calls.len(), 1);
        drop(given_up);
        assert!(waiting.state().calls.is_empty());
        waiting.answer(2, 6); // a late answer
    }

    #[tokio::test]
    async fn the_end_of_the_connection_ends_every_call() {
        let waiting = Waiting::<u8>::default();
        let early = waiting.add(1).expect("open");
        assert!(!waiting.ended());
        waiting.end();
        assert_eq!(early.answer().await, Err(Gone));
        assert_eq!(waiting.add(2).err(), Some(Gone));
        assert!(waiting.ended());
    }
}
