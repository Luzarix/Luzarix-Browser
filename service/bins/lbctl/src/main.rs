//! `lbctl`: every command is one call of the service API; `--json` prints the answer as it is. `frames open` stays
//! until Ctrl+C: a frame delivery ends with the connection that opened it.

#![forbid(unsafe_code)]

mod commands;
mod output;

use clap::Parser;

/// The command line of Luzarix Browser.
#[derive(Debug, Parser)]
#[command(name = "lbctl", version, about)]
struct Cli {
    /// Print the API answer as JSON.
    #[arg(long, global = true)]
    json: bool,
    /// Do not start the service when none runs.
    #[arg(long, global = true)]
    no_start: bool,
    #[command(subcommand)]
    command: commands::Command,
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    let client = format!("lbctl/{}", env!("CARGO_PKG_VERSION"));
    let api = match lb_api_client::connect(&client, &[], !cli.no_start).await {
        Ok(api) => api,
        Err(problem) => {
            eprintln!("lbctl: cannot reach the service: {problem}");
            return std::process::ExitCode::from(2);
        }
    };
    let (method, params) = cli.command.request();
    match api.raw(method, params).await {
        Ok(result) => {
            output::print(method, &result, cli.json);
            if method == "frames.open" {
                let _ = tokio::signal::ctrl_c().await;
            }
            std::process::ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("lbctl: {problem}");
            std::process::ExitCode::FAILURE
        }
    }
}
