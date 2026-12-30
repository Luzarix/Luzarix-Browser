//! The client in use, and the next one when it finds no way any more. A client that was cut off remembers for minutes
//! that no relay answered, also when the connection is back: the next one knows nothing of it and is ready in seconds.
//! The relays it begins with stay the same, they are in its folder.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use crate::network::{Doing, NoCircuit, Trouble};

/// How long one client after another looks for a circuit. The usual one takes a few seconds.
const TURNS: [Duration; 4] = [
    Duration::from_secs(15),
    Duration::from_secs(15),
    Duration::from_secs(15),
    Duration::from_secs(30),
];

/// A client keeps its place at least this long: the next one would not know better.
const LEAST: Duration = Duration::from_secs(10);

/// The place of the client.
pub(super) struct Held<T> {
    client: Mutex<Option<(Arc<T>, Instant)>>,
    /// Held while one is made.
    making: tokio::sync::Mutex<()>,
}

impl<T> Default for Held<T> {
    fn default() -> Self {
        Held {
            client: Mutex::default(),
            making: tokio::sync::Mutex::default(),
        }
    }
}

impl<T: Send + Sync> Held<T> {
    fn place(&self) -> MutexGuard<'_, Option<(Arc<T>, Instant)>> {
        self.client.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The client, if there is one.
    pub(super) fn get(&self) -> Option<Arc<T>> {
        self.place().as_ref().map(|(client, _)| client.clone())
    }

    /// The client; `make` brings it when there is none.
    pub(super) async fn or_make(
        &self,
        make: Doing<'_, Result<Arc<T>, Trouble>>,
    ) -> Result<Arc<T>, Trouble> {
        let _making = self.making.lock().await;
        if let Some(client) = self.get() {
            return Ok(client);
        }
        let client = make.await?;
        *self.place() = Some((client.clone(), Instant::now()));
        Ok(client)
    }

    /// What `build` brings with the client, or with the ones `make` brings after it.
    pub(super) async fn circuit<'m, 'b, C>(
        &self,
        make: impl Fn() -> Doing<'m, Result<Arc<T>, Trouble>>,
        build: impl Fn(Arc<T>) -> Doing<'b, Result<C, NoCircuit>>,
    ) -> Result<C, NoCircuit> {
        let mut why = String::new();
        for turn in TURNS {
            let client = self.or_make(make()).await;
            let client = client.map_err(|trouble| NoCircuit::Failed(trouble.to_string()))?;
            why = match tokio::time::timeout(turn, build(client.clone())).await {
                Ok(Err(NoCircuit::Failed(why))) => why,
                Ok(settled) => return settled,
                Err(_) => "no relay answers".into(),
            };
            self.let_go(client).await;
        }
        Err(NoCircuit::Failed(why))
    }

    /// Makes room for the next client, unless `spent` has lost its place already.
    async fn let_go(&self, spent: Arc<T>) {
        let since = match &*self.place() {
            Some((client, since)) if Arc::ptr_eq(client, &spent) => *since,
            _ => return,
        };
        tokio::time::sleep_until(since + LEAST).await;
        self.place()
            .take_if(|(client, _)| Arc::ptr_eq(client, &spent));
    }
}

#[cfg(test)]
mod tests;
