//! A service for looking at the manager while the first engine is on its way: on the endpoint and in the data folder the
//! environment names, with a test channel whose engine comes slowly (`npm run app:try -- --arriving`). It starts without
//! any engine every time and ends with `service.shutdown`.
//!
//! The files of the channel are in `<data>-channel`: `<engine>.zip.stalled` beside the archive holds the download (from
//! the start on with `LB_TRY_HELD`), a channel without `updates.json` cannot be reached.

mod support;

use std::path::PathBuf;
use std::sync::Arc;

use lb_engine_store::ReleaseChannel;
use lb_server::{EventHub, Server};
use lb_service::Service;
use lb_store::StoreLayout;
use support::releases::{RELEASE_SEED, publish_heavy, zip_name};
use support::update_server::UpdateServer;

const VERSION: &str = "158.0.8127.107";
const SIZE: usize = 60 << 20;
const PACE: usize = 3 << 20;

/// A number of the environment, or the usual one.
fn number(name: &str, usual: usize) -> usize {
    let given = std::env::var(name).ok();
    given.and_then(|text| text.parse().ok()).unwrap_or(usual)
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "runs until service.shutdown: npm run app:try -- --arriving"]
async fn a_service_whose_engine_arrives() {
    // This service forgets the engines in its data folder: never in one that somebody works with.
    let data = PathBuf::from(std::env::var("LB_DATA_DIR").expect("LB_DATA_DIR"));
    let named = data.file_name().map(|name| name.to_string_lossy());
    assert!(
        named.is_some_and(|name| name.contains("(try")),
        "LB_DATA_DIR has to be a folder for trials"
    );
    let endpoint = lb_platform::paths::api_endpoint().expect("endpoint");
    let layout = StoreLayout::new(&data);
    let _ = std::fs::remove_dir_all(layout.engines());
    let events = Arc::new(EventHub::default());
    let (service, _) = Service::open(layout, events.clone()).expect("open");
    let mut folder = data.into_os_string();
    folder.push("-channel");
    let channel = UpdateServer::start(folder.into()).await;
    let (size, pace) = (number("LB_TRY_SIZE", SIZE), number("LB_TRY_PACE", PACE));
    publish_heavy(&channel.folder, &channel.base, VERSION, size, pace);
    if std::env::var_os("LB_TRY_HELD").is_some() {
        let held = format!("{}.stalled", zip_name(VERSION, 1));
        std::fs::write(channel.folder.join(held), "").expect("held");
    }
    let trusted = vec![lb_signing::public_key(&RELEASE_SEED)];
    let releases = ReleaseChannel::new(&channel.channel_url(), trusted).expect("channel");
    service.updates.set_channel(Some(releases));
    let server = Server::new("lbd/0.1.0", service.methods(), events);
    let endpoint = lb_platform::pipe::PipeServer::bind(&endpoint).expect("bind");
    let updates = tokio::spawn(lb_service::updates::run(service.clone()));
    let serving = tokio::spawn(async move { server.run(endpoint).await });
    println!("ready");
    let mut ending = service.shutdown_requested();
    while !*ending.borrow_and_update() {
        if ending.changed().await.is_err() {
            break;
        }
    }
    updates.abort();
    serving.abort();
}
