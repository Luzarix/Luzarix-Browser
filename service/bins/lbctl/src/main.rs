//! `lbctl`: every command is one call of the service API; `--json` prints the answer as it is. `frames open` stays
//! until Ctrl+C: a frame delivery ends with the connection that opened it. `network log` stays too and prints the
//! requests as they come, one line each. `profiles start --wait` answers when the profile runs.

#![forbid(unsafe_code)]

mod commands;
mod output;
mod wait;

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
    let (method, params) = cli.command.request();
    let followed: &[&str] = match method {
        "network.log.subscribe" => &["network.request"],
        _ if cli.command.waits() => &[wait::STATE],
        _ => &[],
    };
    let mut api = match lb_api_client::connect(&client, followed, !cli.no_start).await {
        Ok(api) => api,
        Err(problem) => {
            eprintln!("lbctl: cannot reach the service: {problem}");
            return std::process::ExitCode::from(2);
        }
    };
    let mut answer = api.raw(method, params).await.map_err(|e| e.to_string());
    if let (true, Ok(started)) = (cli.command.waits(), &answer) {
        answer = wait::running(&mut api, started).await;
    }
    match answer {
        Ok(_) if method == "network.log.subscribe" => {
            follow(&mut api, cli.json).await;
            std::process::ExitCode::SUCCESS
        }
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

/// Prints the events the connection listens to until Ctrl+C or until the service ends.
async fn follow(api: &mut lb_api_client::ApiClient, json: bool) {
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => return,
            event = api.events.recv() => match event {
                Some((name, params)) => output::print_event(&name, &params, json),
                None => return,
            },
        }
    }
}
