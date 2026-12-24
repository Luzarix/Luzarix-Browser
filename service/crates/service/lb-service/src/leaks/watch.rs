//! The sockets of the engine's processes while something runs.

use std::collections::HashSet;
use std::future::Future;
use std::time::Duration;

use lb_platform::sockets::{Socket, of_processes};

/// How often the tables are read: a connection lives longer than this, also a refused one.
const EVERY: Duration = Duration::from_millis(150);

/// What was seen, or why nothing could be.
pub(super) type Seen = Result<HashSet<Socket>, String>;

/// Runs `work` and collects the sockets of `pids` until it ends.
pub(super) async fn during<T>(
    work: impl Future<Output = T>,
    pids: &Result<Vec<u32>, String>,
) -> (T, Seen) {
    let pids = match pids {
        Ok(pids) => pids,
        Err(problem) => return (work.await, Err(problem.clone())),
    };
    let mut seen: Seen = Ok(HashSet::new());
    let mut ticks = tokio::time::interval(EVERY);
    tokio::pin!(work);
    loop {
        tokio::select! {
            done = &mut work => return (done, seen),
            _ = ticks.tick() => match of_processes(pids) {
                Ok(sockets) => {
                    if let Ok(seen) = &mut seen {
                        seen.extend(sockets);
                    }
                }
                Err(problem) => seen = Err(problem.to_string()),
            },
        }
    }
}
