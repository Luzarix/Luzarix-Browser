//! `lb-mcp`: the MCP server of Luzarix Browser. It speaks the Model Context Protocol on stdio (one JSON message per
//! line) and turns each tool call into calls of the service API `lba/1`; it holds no state of its own.

#![forbid(unsafe_code)]

mod output;
mod protocol;
mod server;
mod session;
mod tools;

use session::Session;

#[tokio::main]
async fn main() -> std::process::ExitCode {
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
