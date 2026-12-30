use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use lb_profile_schema::locale::CountryCode;
use tokio::time::Instant;

use super::Held;
use crate::network::{Doing, NoCircuit, Trouble};

/// Makes clients: each is a number.
#[derive(Default)]
struct Maker(AtomicU32);

impl Maker {
    fn make(&self) -> Doing<'_, Result<Arc<u32>, Trouble>> {
        Box::pin(async {
            tokio::time::sleep(Duration::from_secs(5)).await;
            Ok(Arc::new(self.0.fetch_add(1, Ordering::Relaxed) + 1))
        })
    }

    fn made(&self) -> u32 {
        self.0.load(Ordering::Relaxed)
    }
}

/// Finds a circuit with the clients from `good` on; the others find nothing and say nothing.
fn silent_before(good: u32) -> impl Fn(Arc<u32>) -> Doing<'static, Result<u32, NoCircuit>> {
    move |client| {
        Box::pin(async move {
            if *client < good {
                std::future::pending::<()>().await;
            }
            Ok(*client)
        })
    }
}

#[tokio::test(start_paused = true)]
async fn a_client_that_finds_nothing_gives_way_to_the_next() {
    let (held, maker) = (Held::default(), Maker::default());
    let begun = Instant::now();
    let found = held.circuit(|| maker.make(), silent_before(2)).await;
    assert_eq!(found, Ok(2));
    assert_eq!(begun.elapsed().as_secs(), 5 + 15 + 5);
    let again = held.circuit(|| maker.make(), silent_before(2)).await;
    assert_eq!((again, maker.made()), (Ok(2), 2), "the good one stays");
}

#[tokio::test(start_paused = true)]
async fn those_who_wait_together_share_the_next_client() {
    let (held, maker) = (Held::default(), Maker::default());
    let one = || held.circuit(|| maker.make(), silent_before(2));
    let found = tokio::join!(one(), one(), one());
    assert_eq!(found, (Ok(2), Ok(2), Ok(2)));
    assert_eq!(maker.made(), 2);
}

#[tokio::test(start_paused = true)]
async fn clients_that_fail_at_once_do_not_chase_each_other() {
    let (held, maker) = (Held::<u32>::default(), Maker::default());
    let begun = Instant::now();
    let build = |_| -> Doing<'static, Result<(), NoCircuit>> {
        Box::pin(async { Err(NoCircuit::Failed("every relay is down".into())) })
    };
    let found = held.circuit(|| maker.make(), build).await;
    assert_eq!(found, Err(NoCircuit::Failed("every relay is down".into())));
    assert_eq!((maker.made(), begun.elapsed().as_secs()), (4, 4 * (5 + 10)));
}

#[tokio::test(start_paused = true)]
async fn a_country_without_an_exit_is_no_reason_for_another_client() {
    let (held, maker) = (Held::<u32>::default(), Maker::default());
    let none = NoCircuit::NoExit(CountryCode("AQ".into()));
    let said = none.clone();
    let build = move |_| -> Doing<'static, Result<(), NoCircuit>> {
        let said = said.clone();
        Box::pin(async { Err(said) })
    };
    assert_eq!(held.circuit(|| maker.make(), build).await, Err(none));
    assert_eq!(maker.made(), 1);
}
