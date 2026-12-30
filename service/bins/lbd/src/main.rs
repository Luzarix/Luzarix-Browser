//! `lbd`, the per-user service of Luzarix Browser: one copy per user, the API on the user's endpoint, profiles under
//! it; it exits on `service.shutdown`, when the user's session ends, or after a quiet period without clients and running
//! profiles.

#![forbid(unsafe_code)]

mod quiet;

use std::sync::Arc;

use lb_server::{EventHub, Server};
use lb_service::Service;
use lb_store::StoreLayout;

/// What `lbd` says to any argument: it has none.
const USAGE: &str = concat!(
    "lbd ",
    env!("CARGO_PKG_VERSION"),
    ", the service of Luzarix Browser. It takes no arguments.\n",
    "LB_DATA_DIR and LB_API_ENDPOINT name another data folder and endpoint; talk to it with lbctl."
);

/// What is logged: of the Tor client's own messages only warnings.
const LOGGED: &str = "info,arti_client=warn,tor_=warn";

/// How long the calls that still run at the end may take to answer.
const LAST_ANSWERS: std::time::Duration = std::time::Duration::from_secs(2);

#[tokio::main]
async fn main() -> std::process::ExitCode {
    // Somebody who asks for help must not get a running service.
    if let Some(argument) = std::env::args().nth(1) {
        println!("{USAGE}");
        return match argument.as_str() {
            "--help" | "-h" | "--version" => std::process::ExitCode::SUCCESS,
            _ => std::process::ExitCode::FAILURE,
        };
    }
    match run().await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("lbd: {problem}");
            std::process::ExitCode::FAILURE
        }
    }
}

/// The profiles are stopped cleanly before the computer shuts down or the user signs out.
fn end_with_the_session(service: &Arc<Service>) {
    let (service, runtime) = (service.clone(), tokio::runtime::Handle::current());
    let listening = lb_platform::session_end::listen(
        "Luzarix Browser is saving the open profiles",
        move || {
            tracing::info!("the session of the user ends");
            runtime.block_on(service.end());
        },
    );
    if let Err(problem) = listening {
        tracing::warn!(%problem, "the end of the user's session will not be heard");
    }
}

/// The loops that run beside the API: checks of the proxies, updates, and what the engines need from Google.
fn background(service: &Arc<Service>) -> Vec<tokio::task::JoinHandle<()>> {
    vec![
        tokio::spawn(lb_service::updates::run(service.clone())),
        tokio::spawn(lb_service::proxy_health::run(service.clone())),
        tokio::spawn(lb_service::tor::run(service.clone())),
        tokio::spawn(lb_service::geoip::run(service.clone())),
        tokio::spawn(lb_service::widevine::run(service.clone())),
        tokio::spawn(lb_service::default_extension::run(service.clone())),
        tokio::spawn(lb_service::own_gpu::run(service.clone())),
        tokio::spawn(lb_service::translation_models::run(service.clone())),
        tokio::spawn(lb_service::chrome_lists::run(service.clone())),
    ]
}

async fn run() -> std::io::Result<()> {
    let folder = lb_platform::paths::data_folder()?;
    let data = folder.path;
    let Some(_instance) = lb_platform::single_instance::acquire(&data.join("lbd.lock"))? else {
        eprintln!("lbd: another copy runs for this user");
        return Ok(());
    };
    // The process id of the copy that holds the lock (tools and tests find the service by it).
    std::fs::write(data.join("lbd.pid"), std::process::id().to_string())?;
    lb_diag::logging::init(&data.join("logs"), "lbd", LOGGED)?;
    let events = Arc::new(EventHub::default());
    let layout = if folder.portable {
        StoreLayout::portable(&data)
    } else {
        StoreLayout::new(&data)
    };
    let (service, problems) =
        Service::open(layout, events.clone()).map_err(|e| std::io::Error::other(e.message))?;
    for problem in problems {
        tracing::warn!(%problem, "while opening the data folder");
    }
    let server = Server::new(
        format!("lbd/{}", lb_service::service::SERVICE_VERSION),
        service.methods(),
        events,
    );
    let endpoint = lb_platform::pipe::PipeServer::bind(&lb_platform::paths::api_endpoint()?)?;
    if let Err(problem) = lb_platform::precedence::go_before_ordinary_programs() {
        tracing::warn!(%problem, "the profiles' network waits its turn like any program");
    }
    tracing::info!(data = %data.display(), portable = folder.portable, "lbd started");
    end_with_the_session(&service);
    let serving = {
        let server = server.clone();
        tokio::spawn(async move { server.run(endpoint).await })
    };
    lb_service::remote_access::open(&service, server.clone()).await;
    let loops = background(&service);
    quiet::until_done(&service, &server, folder.portable).await;
    server.finish(LAST_ANSWERS).await;
    lb_service::remote_access::close(&service).await;
    for one in loops {
        one.abort();
    }
    serving.abort();
    let _ = std::fs::remove_file(data.join("lbd.pid"));
    tracing::info!("lbd stopped");
    Ok(())
}
