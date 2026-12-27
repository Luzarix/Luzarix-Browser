//! `lb-mcp`: the MCP server of Luzarix Browser. It speaks the Model Context Protocol on stdio (one JSON message per
//! line) and turns each tool call into calls of the service API `lba/1`; it holds no state of its own.

#![forbid(unsafe_code)]

mod output;
mod protocol;
mod server;
mod session;
mod tools;

use session::Session;

/// What `lb-mcp` says to any argument: it has none.
const USAGE: &str = concat!(
    "lb-mcp ",
    env!("CARGO_PKG_VERSION"),
    ", the MCP server of Luzarix Browser. It takes no arguments.\n",
    "An AI program starts it and talks to it over stdin and stdout; the name of this file is all it has to know."
);

#[tokio::main]
async fn main() -> std::process::ExitCode {
    // Somebody who asks for help would wait for an answer to the end of time.
    if let Some(argument) = std::env::args().nth(1) {
        println!("{USAGE}");
        return match argument.as_str() {
            "--help" | "-h" | "--version" => std::process::ExitCode::SUCCESS,
            _ => std::process::ExitCode::FAILURE,
        };
    }
    let start_service = std::env::var_os("LB_MCP_NO_START").is_none();
    let session = Session::new(
        format!("lb-mcp/{}", env!("CARGO_PKG_VERSION")),
        start_service,
    );
    let input = tokio::io::BufReader::new(tokio::io::stdin());
    match server::serve(input, tokio::io::stdout(), session).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("lb-mcp: {problem}");
            std::process::ExitCode::FAILURE
        }
    }
}
