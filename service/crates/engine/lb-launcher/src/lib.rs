//! Starts an engine host: a channel open to the current user only, a one-time token, both given to the engine in its
//! environment (never on the command line), the process in its own process group, the connecting process checked.

#![forbid(unsafe_code)]

use std::io;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use lb_control::{ENV_CHANNEL, ENV_TOKEN};
use lb_engine_link::{EngineEvent, EngineLink, HostHello};
use lb_platform::pipe::PipeServer;
use lb_platform::process_group::ProcessGroup;
use tokio::process::{Child, Command};
use tokio::sync::mpsc;

/// What to start.
#[derive(Debug, Clone)]
pub struct LaunchSpec {
    /// Engine executable.
    pub executable: PathBuf,
    /// Command line arguments.
    pub args: Vec<String>,
    /// Extra environment variables.
    pub env: Vec<(String, String)>,
    /// Time for the engine to connect and say hello.
    pub start_timeout: Duration,
}

/// A started engine host.
#[derive(Debug)]
pub struct Host {
    /// Host id (names its channel).
    pub id: String,
    /// The browser process.
    pub process: Child,
    /// Its process group; dropping it ends every process of the host.
    pub group: ProcessGroup,
    /// The `lbc/1` connection.
    pub link: EngineLink,
    /// What the engine said in `host.hello`.
    pub hello: HostHello,
    /// Its events; the channel ends when the host closes it.
    pub events: mpsc::Receiver<EngineEvent>,
}

fn token() -> io::Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// Starts a host and waits until it is connected and ready. A host that ends before is reported at once.
pub async fn launch(spec: &LaunchSpec) -> io::Result<Host> {
    let id = uuid::Uuid::new_v4().to_string();
    let channel = lb_platform::paths::host_endpoint(&id)?;
    let token = token()?;
    let mut endpoint = PipeServer::bind(&channel)?;
    let group = ProcessGroup::new()?;
    let mut command = Command::new(&spec.executable);
    command
        .args(&spec.args)
        .env(ENV_CHANNEL, &channel)
        .env(ENV_TOKEN, &token)
        .kill_on_drop(true);
    for (name, value) in &spec.env {
        command.env(name, value);
    }
    let mut process = command.spawn()?;
    assign(&group, &process)?;
    let pid = process.id();
    let hello = async {
        let stream = endpoint.accept().await?;
        check_peer(&stream, pid)?;
        lb_engine_link::accept(stream, &token, pid).await
    };
    let connected = tokio::time::timeout(spec.start_timeout, async {
        tokio::select! {
            biased;
            connected = hello => connected,
            ended = process.wait() => Err(ended_early(ended?)),
        }
    })
    .await
    .map_err(|_| {
        io::Error::new(
            io::ErrorKind::TimedOut,
            "the engine did not connect in time",
        )
    })?;
    let (link, hello, events) = connected?;
    Ok(Host {
        id,
        process,
        group,
        link,
        hello,
        events,
    })
}

fn ended_early(status: ExitStatus) -> io::Error {
    io::Error::new(
        io::ErrorKind::BrokenPipe,
        format!("the engine ended before it connected ({status})"),
    )
}

#[cfg(windows)]
fn assign(group: &ProcessGroup, process: &Child) -> io::Result<()> {
    let handle = process
        .raw_handle()
        .ok_or_else(|| io::Error::other("the engine exited at once"))?;
    group.assign_raw(handle)
}

#[cfg(not(windows))]
fn assign(group: &ProcessGroup, process: &Child) -> io::Result<()> {
    group.assign_pid(process.id().unwrap_or_default())
}

fn check_peer(stream: &lb_platform::pipe::ServerStream, expected: Option<u32>) -> io::Result<()> {
    match (lb_platform::process_check::client_pid(stream), expected) {
        (Ok(pid), Some(expected)) if pid != expected => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "another process connected to the host channel",
        )),
        _ => Ok(()),
    }
}
