//! The computer's own graphics card through a real engine (ADR 0017): `LB_ENGINE_EXECUTABLE=<engine>/chrome.exe
//! LB_ENGINE_VERSION=<version> cargo test -p lb-service --test own_card -- --ignored --nocapture`.

mod support;

use std::time::Instant;

use lb_platform::host::HostGpu;

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a real engine and a graphics card"]
async fn a_real_engine_reads_the_card() {
    let service = support::setup("own-card").service;
    let mut facts = lb_platform::host::facts();
    // With a second adapter nobody can tell which one draws: the card is read even where it is recorded.
    facts.gpus.push(HostGpu::new("Another Adapter", None));
    let began = Instant::now();
    let read = lb_service::own_gpu::read_card(&service, &facts).await;
    let set = read.expect("the card is read").expect("a set");
    println!(
        "{set} in {:?}, portable: {}",
        began.elapsed(),
        facts.portable
    );
    let catalog = service.catalog.current();
    let own = catalog.own_gpu().expect("the own card");
    assert!(own.webgpu.is_some(), "{}", own.unmasked_renderer);
    let left = std::fs::read_dir(service.layout.root().join("hosts"));
    assert_eq!(left.into_iter().flatten().count(), 0, "no engine is left");
}
