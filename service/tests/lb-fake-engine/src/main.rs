//! The fake engine host as a program: connects to the channel the service named in the environment. (The real engine
//! removes both variables before it starts children; the fake engine starts none.)

#![forbid(unsafe_code)]
// Like the real engine: a program without a console, or Windows opens one for each profile.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::time::Duration;

use lb_control::{ENV_CHANNEL, ENV_TOKEN};
use lb_fake_engine::faults::Faults;

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let channel = std::env::var(ENV_CHANNEL)
        .map_err(|_| std::io::Error::other("no control channel in the environment"))?;
    let token = std::env::var(ENV_TOKEN)
        .map_err(|_| std::io::Error::other("no token in the environment"))?;
    let faults = Faults::from_environment();
    if faults.exit_early {
        std::process::exit(4);
    }
    if let Some(delay) = faults.slow_start {
        tokio::time::sleep(delay).await;
    }
    if let Some(after) = faults.crash_after {
        tokio::spawn(async move {
            tokio::time::sleep(after).await;
            std::process::exit(3);
        });
    }
    let stream = lb_platform::pipe::connect(&channel, Duration::from_secs(10)).await?;
    match faults.disconnect_after {
        Some(after) => {
            let _ = tokio::time::timeout(after, lb_fake_engine::run(stream, &token)).await;
            Ok(())
        }
        None => lb_fake_engine::run(stream, &token).await,
    }
}
