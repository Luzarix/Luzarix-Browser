//! Engine hosts as real processes: the launcher starts the fake engine, the link talks to it, its process group
//! ends it, and a crash is seen.

use std::path::PathBuf;
use std::time::Duration;

use lb_control::host::HostStats;
use lb_launcher::{LaunchSpec, launch};
use lb_supervisor::HostExit;

fn spec(env: Vec<(String, String)>) -> LaunchSpec {
    LaunchSpec {
        executable: PathBuf::from(env!("CARGO_BIN_EXE_lb-fake-engine")),
        args: Vec::new(),
        env,
        start_timeout: Duration::from_secs(20),
    }
}

#[tokio::test]
async fn a_launched_host_answers_and_ends_with_its_group() {
    let mut host = launch(&spec(Vec::new())).await.expect("launch");
    assert_eq!(host.hello.pid, host.process.id().expect("pid"));
    let stats = host
        .link
        .call::<HostStats>(&lb_rpc::Empty {})
        .await
        .expect("stats");
    assert_eq!(stats.processes[0].pid, host.hello.pid);
    drop(host.group);
    // Closing a kill-on-close job ends its processes (Windows reports exit code 0 for them).
    tokio::time::timeout(Duration::from_secs(10), host.process.wait())
        .await
        .expect("the process ends with its group")
        .expect("status");
    assert!(host.events.recv().await.is_none(), "the channel closed");
}

#[tokio::test]
async fn a_crash_is_reported_as_such() {
    let fault = vec![(
        "LB_FAKE_ENGINE_FAULT".to_string(),
        "crash-after:300".to_string(),
    )];
    let mut host = launch(&spec(fault)).await.expect("launch");
    let status = tokio::time::timeout(Duration::from_secs(10), host.process.wait())
        .await
        .expect("ends");
    assert_eq!(
        HostExit::of_status(status, false),
        HostExit::Crashed { code: Some(3) }
    );
}

#[tokio::test]
async fn a_slow_engine_misses_its_start_timeout() {
    let mut slow = spec(vec![(
        "LB_FAKE_ENGINE_FAULT".to_string(),
        "slow-start:5000".to_string(),
    )]);
    slow.start_timeout = Duration::from_millis(500);
    let error = launch(&slow).await.expect_err("too slow");
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
}

#[tokio::test]
async fn an_engine_that_ends_before_it_connects_is_reported_at_once() {
    let lost = spec(vec![(
        "LB_FAKE_ENGINE_FAULT".to_string(),
        "exit-early".to_string(),
    )]);
    let begun = std::time::Instant::now();
    let error = launch(&lost).await.expect_err("ended");
    assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    assert!(error.to_string().contains("ended before it connected"));
    assert!(begun.elapsed() < lost.start_timeout / 2);
}
