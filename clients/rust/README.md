# luzarix-browser — Rust client of Luzarix Browser

Talks to the per-user service `lbd` over the local API `lba/1` ([`docs/reference/api.md`](../../docs/reference/api.md)).
A thin layer over the crates the service is built from, so the types are the contract itself. A member of the workspace
in `service/`; Windows and macOS (page frames as shared textures, the screen window: Windows).

```toml
[dependencies]
luzarix-browser = { git = "https://github.com/Luzarix/Luzarix-Browser" }
```

```rust
use luzarix_browser::api::common::selectors::ProfileSelector;
use luzarix_browser::api::events::profile::ProfileStateChanged;
use luzarix_browser::api::methods::profiles::info::RunStatus;
use luzarix_browser::api::methods::profiles::start::{ProfileStartParams, ProfilesStart};

let (browser, mut events) = luzarix_browser::connect("my-program/1.0", &["profile.*", "page.*"]).await?;
let start = ProfileStartParams {
    profile: ProfileSelector("Shop".into()),
    window_mode: None,
    engine: None,
    confirm_errors: false,
};
browser.call::<ProfilesStart>(&start).await?;
events.wait(|state: &ProfileStateChanged| state.status == RunStatus::Running).await;
```

- **Calls** are typed: `browser.call::<M>(&params)` for a method `M` of `api::methods`; `browser.raw(name, json)`
  reaches a method a newer service has. `Browser` is cheap to clone and usable from any task.
- **Errors**: `CallError::Api` carries the service's error object (`data.kind`, `data.retryable`), `CallError::Io` a
  broken connection.
- **Events**: list the ones you want in `connect`, then `events.next()` or `events.wait::<E>(…)`.
- **The service starts on demand** (`lbd` from `LB_LBD`, next to your program or the installed one);
  `connect_running` fails instead. `LB_API_ENDPOINT` names another endpoint. `LB_LBD` with the `lbd` of a
  [portable copy](../../docs/guides/portable.md) means the service of that copy. A Tokio runtime is needed.
- **Frames** of a page ([`docs/reference/frames.md`](../../docs/reference/frames.md)): `frames::FrameReader` for shared
  memory, `frames::SharedTextures` for GPU textures (Windows).
- **A view of a page**: `screen` (a Direct3D 11 window that reports the mouse and the keyboard) and `view` (window
  points to page points, events to input calls). See
  [`docs/guides/embedding-rust.md`](../../docs/guides/embedding-rust.md) and the program
  [`examples/rust-view`](../examples/rust-view/src/main.rs).

## Tests

```
cargo build --workspace            # in service/: lbd and the fake engine
cargo test -p luzarix-browser      # a real lbd on its own data folder and endpoint, the fake engine as the engine
```
