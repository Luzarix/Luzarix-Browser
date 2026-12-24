//! The session with the service, the window and the tasks between them.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use luzarix_browser::api::common::selectors::{ProfileSelector, ProfileTarget};
use luzarix_browser::api::events::page::PageCursor;
use luzarix_browser::api::events::profile::ProfileStateChanged;
use luzarix_browser::api::methods::frames::close::{FramesClose, FramesCloseParams};
use luzarix_browser::api::methods::frames::open::{
    FramesHandle, FramesKind, FramesOpen, FramesOpenParams,
};
use luzarix_browser::api::methods::pages::open::{PageOpenParams, PagesOpen};
use luzarix_browser::api::methods::profiles::get::ProfilesGet;
use luzarix_browser::api::methods::profiles::info::{ProfileInfo, RunStatus};
use luzarix_browser::api::methods::profiles::start::{ProfileStartParams, ProfilesStart};
use luzarix_browser::screen::{HostHandle, HostWindow, ScreenInput, ScreenWindow};
use luzarix_browser::view::{Geometry, forward};
use luzarix_browser::{Browser, Events};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::Arguments;
use crate::render::{Render, Source};

type Failure = Box<dyn std::error::Error>;

/// How long a profile may take to start.
const START_LIMIT: Duration = Duration::from_secs(60);

/// What the window needs of the service.
struct Session {
    browser: Browser,
    events: Events,
    info: ProfileInfo,
    delivery: FramesHandle,
}

pub(crate) fn run(arguments: &Arguments) -> Result<(), Failure> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let session = runtime.block_on(open(arguments))?;
    let (width, height) = (session.delivery.width, session.delivery.height);
    let title = format!("{} — rust-view", arguments.profile);
    let host = HostWindow::create(&title, width, height)?;
    let geometry = Arc::new(Mutex::new(Geometry::default()));
    let (screen, input) = screen(&host, &geometry)?;
    host.handle().content(width, height);
    let render = Render::start(Source {
        screen: screen.hwnd(),
        ring: session.delivery.name.clone(),
        textures: session.delivery.kind == FramesKind::Texture,
        geometry: geometry.clone(),
        host: host.handle(),
    })?;
    let profile = ProfileSelector(arguments.profile.clone());
    runtime.spawn(forward(
        session.browser.clone(),
        profile.clone(),
        None,
        geometry,
        input,
    ));
    runtime.spawn(follow(session.events, session.info, host.handle()));
    close_after(&runtime, arguments.seconds, host.handle());

    host.run();

    let drawn = render.stop();
    screen.destroy();
    let close = FramesCloseParams {
        profile,
        frames: session.delivery.frames,
    };
    // The delivery also ends with the connection; a service that is gone needs no word.
    let _ = runtime.block_on(session.browser.call::<FramesClose>(&close));
    println!("{drawn}");
    Ok(())
}

/// Connects, starts the profile, opens the address and asks for the page's frames.
async fn open(arguments: &Arguments) -> Result<Session, Failure> {
    let name = concat!("rust-view/", env!("CARGO_PKG_VERSION"));
    let wanted = ["profile.state", "page.cursor"];
    let (browser, mut events) = luzarix_browser::connect(name, &wanted).await?;
    let profile = ProfileSelector(arguments.profile.clone());
    let info = running(&browser, &mut events, &profile).await?;
    if let Some(url) = &arguments.url {
        let params = PageOpenParams {
            profile: profile.clone(),
            url: Some(url.clone()),
            background: false,
            wait: Default::default(),
            timeout_ms: None,
        };
        browser.call::<PagesOpen>(&params).await?;
    }
    let params = FramesOpenParams {
        profile,
        page: None,
        kind: if arguments.ring {
            FramesKind::Ring
        } else {
            FramesKind::Texture
        },
        max_fps: Some(60),
        max_size: None,
    };
    let delivery = browser.call::<FramesOpen>(&params).await?;
    Ok(Session {
        browser,
        events,
        info,
        delivery,
    })
}

/// The profile once it is running.
async fn running(
    browser: &Browser,
    events: &mut Events,
    profile: &ProfileSelector,
) -> Result<ProfileInfo, Failure> {
    let target = ProfileTarget {
        profile: profile.clone(),
    };
    let info = browser.call::<ProfilesGet>(&target).await?;
    if info.status == RunStatus::Running {
        return Ok(info);
    }
    if info.status != RunStatus::Starting {
        let start = ProfileStartParams {
            profile: profile.clone(),
            window_mode: None,
            engine: None,
            confirm_errors: false,
        };
        browser.call::<ProfilesStart>(&start).await?;
    }
    let settled = events.wait(|state: &ProfileStateChanged| {
        state.id == info.profile.id && state.status != RunStatus::Starting
    });
    let state = tokio::time::timeout(START_LIMIT, settled)
        .await?
        .ok_or("the service closed the connection")?;
    match state.status {
        RunStatus::Running => Ok(info),
        status => Err(format!("the profile did not start: {status:?}, {:?}", state.error).into()),
    }
}

/// The screen window in `host`, and what it reports.
fn screen(
    host: &HostWindow,
    geometry: &Arc<Mutex<Geometry>>,
) -> Result<(ScreenWindow, UnboundedReceiver<ScreenInput>), Failure> {
    let (sender, receiver) = unbounded_channel();
    let screen = ScreenWindow::create(
        host.hwnd(),
        Box::new(move |event| {
            let _ = sender.send(event);
        }),
    )?;
    let geometry = geometry.clone();
    host.attach(
        screen.hwnd(),
        Box::new(move |width, height| {
            if let Ok(mut current) = geometry.lock() {
                current.view = (width, height);
            }
        }),
    );
    Ok((screen, receiver))
}

/// Shows the page's cursor; closes the window when the profile stops or the service goes.
async fn follow(mut events: Events, info: ProfileInfo, host: HostHandle) {
    while let Some(event) = events.next().await {
        if let Some(change) = event.decode::<PageCursor>() {
            if change.profile == info.profile.id {
                host.cursor(&change.cursor);
            }
        } else if let Some(state) = event.decode::<ProfileStateChanged>()
            && state.id == info.profile.id
            && state.status != RunStatus::Running
        {
            break;
        }
    }
    host.close();
}

fn close_after(runtime: &tokio::runtime::Runtime, seconds: Option<u64>, host: HostHandle) {
    if let Some(seconds) = seconds {
        runtime.spawn(async move {
            tokio::time::sleep(Duration::from_secs(seconds)).await;
            host.close();
        });
    }
}
