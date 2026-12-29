//! The reading itself: an engine host of its own that no client sees, on a folder that goes with it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use lb_api::common::selectors::ProfileSelector;
use lb_api::methods::pages::open::{PageOpenParams, PagesOpen};
use lb_api::methods::script::evaluate::{EvaluateParams, ScriptEvaluate, ScriptWorld};
use lb_catalog::reading::GpuReading;
use lb_control::contexts::{ContextOpenParams, ContextsOpen};
use lb_control::route::{ContextPaths, ContextSettings, DataKey};
use lb_engine_link::EngineLink;
use lb_engine_store::EngineInstall;
use lb_gateway::Way;
use lb_launcher::Host;
use lb_profile_schema::start::WindowMode;
use lb_profile_schema::{ProfileId, Seed};

use crate::fingerprint::{empty_state, host_os, shell};
use crate::runtime::{in_use, launch, model, network, pid_files};
use crate::service::Service;

/// What the page is asked: the card's part of the collector, which records devices for the catalogue.
const CARD: &str = include_str!("../../../../../../tools/collector/gpu.js");

/// A page of the engine's own: WebGPU is there for secure pages only, which a blank tab is not, and nothing is loaded
/// from anywhere.
const PAGE: &str = "chrome://version/";

/// Limit of the script (WebGPU's first adapter takes a moment on a cold start).
const LIMIT: Duration = Duration::from_secs(30);

/// What the names of the folders begin with.
const SCRATCH: &str = ".reading-";

/// The folder of a reading; it goes with the value.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Removes what an interrupted reading left behind.
pub fn clean_scratch(service: &Service) {
    let entries = std::fs::read_dir(service.layout.catalog());
    for entry in entries.into_iter().flatten().filter_map(Result::ok) {
        if entry.file_name().to_string_lossy().starts_with(SCRATCH) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// What a page reads of the card with `install`.
pub(super) async fn reading(
    service: &Service,
    install: &EngineInstall,
) -> Result<GpuReading, String> {
    let id = ProfileId(uuid::Uuid::new_v4());
    let name = format!("{SCRATCH}{}", id.0);
    let scratch = Scratch(service.layout.catalog().join(name));
    let blocked = Way::Blocked("the computer's graphics card is being read".into());
    let network = network::open_way(service, id.0.to_string(), blocked.into(), None).await?;
    let params = context(id, &scratch.0, network.route())?;
    let host_data = scratch.0.join("host");
    launch::prepare_host_folder(&host_data, "en-US").map_err(|e| e.to_string())?;
    let spec = launch::spec(install, &host_data, &params, network.environment());
    let host = lb_launcher::launch(&spec).await;
    let host = host.map_err(|e| format!("the engine did not start: {e}"))?;
    if let Some(pid) = host.process.id() {
        let _ = pid_files::write(&service.layout, &host.id, pid, &install.executable);
    }
    let answer = ask(&host.link, &params).await;
    end(service, host, Path::new(&params.paths.user_data)).await;
    answer
}

/// Everything a context needs, with a card nobody claims: what the catalogue does not know, the engine leaves as it is.
fn context(
    id: ProfileId,
    folder: &Path,
    route: lb_control::route::NetworkRoute,
) -> Result<ContextOpenParams, String> {
    let catalog = lb_catalog::builtin::catalog().map_err(|e| e.to_string())?;
    let os = Some(host_os());
    let request = lb_api::methods::fingerprint::generate::FingerprintRequest {
        os,
        ..Default::default()
    };
    let seed = Seed::from_bytes([0; Seed::LEN]);
    let model = lb_generator::generate(&request, &seed, catalog, false, None);
    let mut device = model.map_err(|e| e.0)?.device;
    device.gpu.set.0 = "this-computer/unread".into();
    device.graphics_driver = None;
    let mut profile = shell(device, None, None);
    profile.id = id;
    let path = |name: &str| folder.join(name).to_string_lossy().into_owned();
    Ok(ContextOpenParams {
        profile: id,
        model: Box::new(model::engine_model(catalog, &profile, &empty_state(id))),
        network: route,
        data_key: DataKey([0; 32]),
        paths: ContextPaths {
            user_data: path("user-data"),
            downloads: path("downloads"),
        },
        settings: ContextSettings {
            window_mode: WindowMode::Offscreen,
            restore_session: false,
            urls: Vec::new(),
            extensions: Vec::new(),
            extension_changes: None,
            blocking: Default::default(),
            system_clipboard: false,
        },
    })
}

async fn ask(link: &EngineLink, params: &ContextOpenParams) -> Result<GpuReading, String> {
    let opened = link.call::<ContextsOpen>(params).await;
    opened.map_err(|e| format!("the engine refused the model: {}", e.message))?;
    // A page of its own: the one a browser starts with is still on its way.
    let profile = ProfileSelector(params.profile.0.to_string());
    let open = PageOpenParams {
        profile: profile.clone(),
        url: Some(PAGE.into()),
        background: false,
        wait: Default::default(),
        timeout_ms: None,
    };
    let page = link.call::<PagesOpen>(&open).await;
    let page = page.map_err(|e| format!("the engine opened no page: {}", e.message))?;
    let script = EvaluateParams {
        profile,
        page: Some(page.id),
        expression: format!(
            "(async () => {{\n{CARD}\nreturn {{webgl: webgl(), webgpu: await webgpu()}};\n}})()"
        ),
        world: ScriptWorld::Isolated,
        await_promise: true,
        timeout_ms: Some(LIMIT.as_millis() as u32),
    };
    let answer = link.call::<ScriptEvaluate>(&script).await;
    let answer = answer.map_err(|e| e.message)?;
    if let Some(exception) = answer.exception {
        return Err(exception);
    }
    serde_json::from_value(answer.value).map_err(|e| format!("the page's answer: {e}"))
}

/// Ends the engine and waits until its files are free to be removed.
async fn end(service: &Service, host: Host, user_data: &Path) {
    let Host {
        id,
        mut process,
        group,
        ..
    } = host;
    drop(group);
    let _ = process.wait().await;
    pid_files::remove(&service.layout, &id);
    let _ = in_use::until_free(user_data).await;
}
