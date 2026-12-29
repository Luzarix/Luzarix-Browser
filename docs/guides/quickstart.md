# Quick start

Luzarix Browser is a service, `lbd`, that owns your browser profiles and runs each one in its own Chromium-based
engine. Everything — the manager, the command line, the libraries, the MCP server — talks to the service over one local
API, [`lba/1`](../reference/api.md); the other [guides](README.md) go further. This page makes a profile, starts it,
opens a page and reads it.

## With the command line

The installer puts `lbctl` into `%LOCALAPPDATA%\Programs\Luzarix Browser`; run it from there or add the folder to your
PATH. Without the manager and an installer: [the browser without the manager](command-line.md).

<!-- example: examples/quickstart.lbctl -->
```
lbctl profiles create Shop --os windows --country DE
lbctl profiles start Shop --wait
lbctl pages open Shop https://example.com/login
lbctl tracer snapshot Shop --text
lbctl profiles stop Shop
```

`--wait` comes back when the profile runs; without it `profiles start` returns at once, and the page calls have to wait
for `running`.

The service starts by itself when none runs and ends after a quiet period with no running profile and no client
(`service.settings.set`, `idle_exit_minutes`). Add `--json` to any command to see the API answer as it is.

## With a library

The Python program makes the profile `Shop` itself (delete the one made above first); the Go and Rust programs start
the one that exists.

Python ([`clients/python`](../../clients/python/README.md), `pip install` from this repository):

<!-- example: examples/quickstart.py -->
```python
"""The first steps: a profile, a page, what the page shows."""

from luzarix_browser import Client

with Client.connect(events=["profile.*", "page.*"]) as browser:
    browser.profiles.create(meta={"name": "Shop"}, device={"generate": {"os": "windows", "country": "DE"}})
    browser.profiles.start(profile="Shop")
    browser.wait_event("profile.state", lambda p: p.get("status") == "running", timeout=120)
    browser.pages.open(profile="Shop", url="https://example.com/login")
    print(browser.tracer.snapshot(profile="Shop", format="text")["text"])
    browser.profiles.stop(profile="Shop")
```

Go ([`clients/go`](../../clients/go/README.md)):

<!-- example: ../../clients/go/examples/quickstart/main.go -->
```go
// Command quickstart starts the profile "Shop", opens a page and stops the profile. Run with Luzarix
// Browser installed or LB_LBD naming an `lbd`:
//
//	go run ./examples/quickstart
package main

import (
	"context"
	"fmt"
	"log"
	"time"

	lb "github.com/Luzarix/Luzarix-Browser/clients/go/luzarixbrowser"
)

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}

func run() error {
	ctx, cancel := context.WithTimeout(context.Background(), 2*time.Minute)
	defer cancel()
	client, err := lb.Connect(ctx, lb.Options{Client: "quickstart/1.0", Events: []string{"profile.*"}, StartService: true})
	if err != nil {
		return err
	}
	defer client.Close()
	target := map[string]any{"profile": "Shop"}
	if err := client.Call(ctx, lb.MethodProfilesStart, target, nil); err != nil {
		return err
	}
	for event := range client.Events() {
		var state struct{ Status string }
		if event.Name == lb.EventProfileState && event.Decode(&state) == nil && state.Status == "running" {
			break
		}
	}
	if err := client.Call(ctx, lb.MethodPagesOpen,
		map[string]any{"profile": "Shop", "url": "https://example.com/login"}, nil); err != nil {
		return err
	}
	fmt.Println("the page is open")
	// Another program made the profile (`lbctl`, say), so stopping it takes `force`.
	return client.Call(ctx, lb.MethodProfilesStop, map[string]any{"profile": "Shop", "force": true}, nil)
}
```

Rust ([`clients/rust`](../../clients/rust/README.md)); to show the page inside your own program see
[embedding in Rust](embedding-rust.md):

<!-- example: ../../clients/rust/examples/quickstart.rs -->
```rust
//! Starts the profile "Shop", opens a page and stops the profile: `cargo run -p luzarix-browser --example quickstart`.

use luzarix_browser::api::events::profile::ProfileStateChanged;
use luzarix_browser::api::methods::profiles::info::RunStatus;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (browser, mut events) =
        luzarix_browser::connect("quickstart/1.0", &["profile.state"]).await?;
    browser
        .raw("profiles.start", json!({"profile": "Shop"}))
        .await?;
    events
        .wait(|state: &ProfileStateChanged| state.status == RunStatus::Running)
        .await
        .ok_or("the service closed the connection")?;
    let page = json!({"profile": "Shop", "url": "https://example.com/login"});
    browser.raw("pages.open", page).await?;
    println!("the page is open");
    // Another program made the profile (`lbctl`, say), so stopping it takes `force`.
    let stop = json!({"profile": "Shop", "force": true});
    browser.raw("profiles.stop", stop).await?;
    Ok(())
}
```

A web page or a program on another computer uses the same API over the network, once you allow it:
[remote access](remote-access.md).

## For an AI assistant

[`lb-mcp`](mcp.md) offers the same as tools: list, start and stop profiles, open a page, read it as text, click and
type by `ref`, take a screenshot.

## What to know first

- A **profile** is a whole browser identity: its fingerprint, its sessions, its proxy. Starting it twice is refused;
  stopping it saves its cookies and storage.
- A **page** is a tab of a running profile (`p1`, `p2`, …). Methods that take `page` use the active tab when it is left
  out.
- An **element** is named by a `ref` from the page model (`f0:n12`, valid while its document lives) or by a query
  (`css`, `xpath`, `text`, `role`). Actions go through native input: the page sees a user.
- A **dialog** (an `alert`, a login, a request for a permission, Chrome's question before a site without HTTPS) waits
  until it is answered: `dialog.opened` tells of it, `dialogs.answer` presses its button.
- Errors carry a `kind` (`not_found`, `conflict`, `force_required`, …). A profile created by another program is changed
  or stopped only with `force`.
- Every call that changes something may carry a `request_id`: a retry with the same id is answered once.
