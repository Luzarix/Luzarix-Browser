//! `rust-view <profile>`: a window that shows the page of a profile and sends the mouse and the keyboard to it — the
//! embedding of `docs/guides/embedding-rust.md`. Windows only.

#![forbid(unsafe_code)]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod render;

use clap::Parser;

/// Shows the page of a profile in a window.
#[derive(Debug, Parser)]
#[cfg_attr(not(windows), allow(dead_code))]
struct Arguments {
    /// The profile, by name or id; started when it is not running.
    profile: String,
    /// Open this address in a new tab first.
    #[arg(long)]
    url: Option<String>,
    /// Take pictures from shared memory, not from shared GPU textures.
    #[arg(long)]
    ring: bool,
    /// Close the window after this many seconds.
    #[arg(long)]
    seconds: Option<u64>,
}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    app::run(&Arguments::parse())
}

#[cfg(not(windows))]
fn main() {
    let _ = Arguments::parse();
    eprintln!("rust-view draws with Direct3D 11: Windows only");
    std::process::exit(1);
}
