//! Windows behaviour of the platform layer: pipes, their access list, job objects, DPAPI, single instance.

#![cfg(windows)]

use std::os::windows::io::AsRawHandle;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use lb_platform::pipe::{PipeServer, connect, current_user_sid, describe_access};
use lb_platform::precedence::go_before_ordinary_programs;
use lb_platform::process_group::ProcessGroup;
use lb_platform::{protect, single_instance};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn unique(name: &str) -> String {
    format!(r"\\.\pipe\lb-platform-test-{name}-{}", std::process::id())
}

#[tokio::test]
async fn a_pipe_carries_bytes_both_ways() {
    let name = unique("echo");
    let mut server = PipeServer::bind(&name).expect("bind");
    let accept = tokio::spawn(async move {
        let mut stream = server.accept().await.expect("accept");
        let mut buffer = [0u8; 5];
        stream.read_exact(&mut buffer).await.expect("read");
        stream.write_all(&buffer).await.expect("write");
    });
    let mut client = connect(&name, Duration::from_secs(5))
        .await
        .expect("connect");
    client.write_all(b"hello").await.expect("send");
    let mut answer = [0u8; 5];
    client.read_exact(&mut answer).await.expect("receive");
    assert_eq!(&answer, b"hello");
    accept.await.expect("server task");
}

#[tokio::test]
async fn clients_that_went_away_at_once_do_not_end_the_server() {
    let name = unique("gone");
    let mut server = PipeServer::bind(&name).expect("bind");
    let served = tokio::spawn(async move {
        loop {
            // Let some of them come and go before their turn.
            tokio::time::sleep(Duration::from_millis(30)).await;
            let mut stream = server.accept().await.expect("accept");
            let mut buffer = [0u8; 5];
            if stream.read_exact(&mut buffer).await.is_ok() {
                return buffer;
            }
        }
    });
    let patience = Duration::from_secs(5);
    for _ in 0..5 {
        drop(connect(&name, patience).await.expect("connect"));
    }
    let mut client = connect(&name, patience).await.expect("connect");
    client.write_all(b"hello").await.expect("send");
    assert_eq!(&served.await.expect("server task"), b"hello");
}

#[tokio::test]
async fn a_second_server_cannot_take_the_name() {
    let name = unique("single");
    let _first = PipeServer::bind(&name).expect("first");
    assert!(PipeServer::bind(&name).is_err());
}

/// The short name SDDL gives a well-known account in place of its SID: the built-in administrator (RID 500, the user of
/// a hosted CI runner) is `LA`, the built-in guest (501) `LG`. An ordinary user stays a SID (nothing matches).
fn account_alias(sid: &str) -> String {
    match sid.rsplit('-').next() {
        Some("500") => ";;;LA)".to_owned(),
        Some("501") => ";;;LG)".to_owned(),
        _ => sid.to_owned(),
    }
}

#[test]
fn the_built_in_accounts_have_their_sddl_aliases() {
    assert_eq!(account_alias("S-1-5-21-1-2-3-500"), ";;;LA)");
    assert_eq!(account_alias("S-1-5-21-1-2-3-501"), ";;;LG)");
    assert_eq!(account_alias("S-1-5-21-1-2-3-1001"), "S-1-5-21-1-2-3-1001");
}

#[tokio::test]
async fn the_access_list_names_the_current_user_only() {
    let server = PipeServer::bind(&unique("acl")).expect("bind");
    let sddl = describe_access(server.pending()).expect("describe");
    let sid = current_user_sid().expect("sid");
    assert!(sddl.starts_with("D:P"), "{sddl}");
    assert_eq!(sddl.matches("(A;").count(), 1, "{sddl}");
    assert!(
        sddl.contains(&sid) || sddl.contains(&account_alias(&sid)),
        "{sddl}"
    );
    assert!(
        !sddl.contains(";WD)") && !sddl.contains(";AU)") && !sddl.contains(";NU)"),
        "{sddl}"
    );
}

#[test]
fn closing_the_group_ends_its_processes() {
    let group = ProcessGroup::new().expect("job");
    let mut child = Command::new("ping")
        .args(["-n", "60", "127.0.0.1"])
        .stdout(Stdio::null())
        .spawn()
        .expect("spawn");
    group.assign(&child).expect("assign");
    drop(group);
    let deadline = Instant::now() + Duration::from_secs(10);
    while child.try_wait().expect("wait").is_none() {
        assert!(Instant::now() < deadline, "the child outlived its group");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_group_that_is_to_end_goes_before_ordinary_programs() {
    use windows_sys::Win32::System::Threading::{GetPriorityClass, HIGH_PRIORITY_CLASS};

    let group = ProcessGroup::new().expect("job");
    let mut child = Command::new("ping")
        .args(["-n", "60", "127.0.0.1"])
        .stdout(Stdio::null())
        .spawn()
        .expect("spawn");
    group.assign(&child).expect("assign");
    group.hurry().expect("hurry");
    // SAFETY: the handle belongs to `child`, which lives across the call.
    let class = unsafe { GetPriorityClass(child.as_raw_handle().cast()) };
    assert_eq!(class, HIGH_PRIORITY_CLASS);
    drop(group);
    child.wait().expect("ended with its group");
}

#[test]
fn a_process_that_goes_first_starts_ordinary_programs() {
    use windows_sys::Win32::System::Threading::{
        ABOVE_NORMAL_PRIORITY_CLASS, GetCurrentProcess, GetPriorityClass, NORMAL_PRIORITY_CLASS,
        SetPriorityClass,
    };

    // SAFETY: the handle of the current process is always valid, and the child lives across its call.
    let class = |process| unsafe { GetPriorityClass(process) };
    // SAFETY: as above.
    let this = unsafe {
        let this = GetCurrentProcess();
        SetPriorityClass(this, NORMAL_PRIORITY_CLASS);
        this
    };
    go_before_ordinary_programs().expect("above the ordinary place");
    assert_eq!(class(this), ABOVE_NORMAL_PRIORITY_CLASS);
    let mut child = Command::new("ping")
        .args(["-n", "60", "127.0.0.1"])
        .stdout(Stdio::null())
        .spawn()
        .expect("spawn");
    let of_child = class(child.as_raw_handle().cast());
    child.kill().expect("kill");
    child.wait().expect("wait");
    assert_eq!(of_child, NORMAL_PRIORITY_CLASS);
}

#[test]
fn protected_data_comes_back_only_with_the_same_entropy() {
    let sealed = protect::protect(b"profile key", b"lb-test").expect("protect");
    assert_ne!(sealed.as_slice(), b"profile key");
    assert_eq!(
        protect::unprotect(&sealed, b"lb-test").expect("unprotect"),
        b"profile key"
    );
    assert!(protect::unprotect(&sealed, b"other").is_err());
    let mut tampered = sealed.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0xff;
    assert!(protect::unprotect(&tampered, b"lb-test").is_err());
}

#[test]
fn only_one_instance_holds_the_lock() {
    let path = std::env::temp_dir().join(format!("lb-platform-test-{}.lock", std::process::id()));
    let first = single_instance::acquire(&path).expect("first");
    assert!(first.is_some());
    assert!(single_instance::acquire(&path).expect("second").is_none());
    drop(first);
    assert!(single_instance::acquire(&path).expect("third").is_some());
    let _ = std::fs::remove_file(path);
}
