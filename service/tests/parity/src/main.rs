//! `lb-parity`: collect the signals of a running profile into a file, or compare two such files.
//!
//! ```text
//! lb-parity collect Shop-EU-014 --out visible.json         # start the profile with --window visible first
//! lb-parity collect Shop-EU-014 --out offscreen.json       # … and again with --window offscreen
//! lb-parity diff visible.json offscreen.json --markdown parity.md
//! lb-parity diff host-profile.json chrome.json --noise-allowed
//! ```

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use lb_parity::{Options, Signals, compare, request, signals};

/// The parity tool of Luzarix Browser.
#[derive(Debug, Parser)]
#[command(name = "lb-parity", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Collect the signals of a running profile's page into a JSON file.
    Collect {
        /// Profile id or name.
        profile: String,
        /// Page id; the active page by default.
        #[arg(long)]
        page: Option<String>,
        /// The file to write.
        #[arg(long)]
        out: PathBuf,
    },
    /// Compare two collections; the exit code is 1 when they differ.
    Diff {
        /// First collection.
        first: PathBuf,
        /// Second collection.
        second: PathBuf,
        /// The noise signals may differ (a profile against real Chrome).
        #[arg(long)]
        noise_allowed: bool,
        /// Also write the report to this Markdown file.
        #[arg(long)]
        markdown: Option<PathBuf>,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    let outcome = match Cli::parse().command {
        Command::Collect { profile, page, out } => collect(&profile, page.as_deref(), &out).await,
        Command::Diff {
            first,
            second,
            noise_allowed,
            markdown,
        } => diff(
            &first,
            &second,
            Options { noise_allowed },
            markdown.as_ref(),
        ),
    };
    match outcome {
        Ok(code) => code,
        Err(problem) => {
            eprintln!("lb-parity: {problem}");
            ExitCode::from(2)
        }
    }
}

async fn collect(profile: &str, page: Option<&str>, out: &PathBuf) -> Result<ExitCode, String> {
    let client = format!("lb-parity/{}", env!("CARGO_PKG_VERSION"));
    let api = lb_api_client::connect(&client, &[], false)
        .await
        .map_err(|e| format!("cannot reach the service: {e}"))?;
    let (method, params) = request(profile, page);
    let result = api.raw(method, params).await.map_err(|e| e.to_string())?;
    let collected = signals(&result)?;
    let text = serde_json::to_string_pretty(&collected).map_err(|e| e.to_string())?;
    std::fs::write(out, text).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("{} signals written to {}", collected.len(), out.display());
    Ok(ExitCode::SUCCESS)
}

fn diff(
    first: &PathBuf,
    second: &PathBuf,
    options: Options,
    markdown: Option<&PathBuf>,
) -> Result<ExitCode, String> {
    let read = |path: &PathBuf| -> Result<Signals, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    };
    let report = compare(&read(first)?, &read(second)?, options);
    let name = |path: &PathBuf| {
        path.file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().into_owned())
    };
    let text = report.to_markdown(&name(first), &name(second));
    print!("{text}");
    if let Some(path) = markdown {
        std::fs::write(path, &text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(if report.passed() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
