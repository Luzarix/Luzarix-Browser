//! The writer task of a connection: the queue of answers and events, in its order.

use tokio::sync::mpsc;
use tokio::time::timeout;

use crate::terms::{Ending, Limits};
use crate::transport::{End, Outgoing};

/// Writes the queue to the client until nobody can queue more, the transport fails, or the session is `over` and what
/// it queued is written. A network client (`limits`) is asked for a sign of life when there is nothing to send, and
/// given up when it takes nothing for too long.
pub(crate) async fn write<O: Outgoing>(
    mut outgoing: O,
    mut queue: mpsc::Receiver<Vec<u8>>,
    limits: Option<Limits>,
    mut over: Ending,
) {
    let end = loop {
        let next = tokio::select! {
            biased;
            next = next(&mut queue, limits) => next,
            end = over.ended() => break end,
        };
        let Some(message) = next else {
            break over.known().unwrap_or(End::Left);
        };
        if !send(&mut outgoing, message, limits).await {
            return;
        }
    };
    outgoing.close(end).await;
}

/// The next message, or an empty turn when there was none for a while; `None` at the end of the queue.
async fn next(
    queue: &mut mpsc::Receiver<Vec<u8>>,
    limits: Option<Limits>,
) -> Option<Option<Vec<u8>>> {
    match limits {
        None => queue.recv().await.map(Some),
        Some(limits) => match timeout(limits.beat, queue.recv()).await {
            Ok(line) => line.map(Some),
            Err(_) => Some(None),
        },
    }
}

/// Sends a message, or asks for a sign of life; false when the client is gone.
async fn send<O: Outgoing>(
    outgoing: &mut O,
    next: Option<Vec<u8>>,
    limits: Option<Limits>,
) -> bool {
    let size = next.as_ref().map_or(0, Vec::len);
    let sending = async {
        match next {
            Some(line) => outgoing.send(line).await,
            None => outgoing.ping().await,
        }
    };
    match limits {
        None => sending.await.is_ok(),
        Some(limits) => matches!(timeout(limits.patience(size), sending).await, Ok(Ok(()))),
    }
}
