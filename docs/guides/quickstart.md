# Quick start

Luzarix Browser is a service, `lbd`, that owns your browser profiles and runs each one in its own Chromium-based
engine. Everything — the manager, the command line, the libraries, the MCP server — talks to the service over one local
API, [`lba/1`](../api.md); the other [guides](README.md) go further. This page makes a profile, starts it, opens a page and reads it.

## With the command line

```
lbctl profiles create Shop --os windows --country DE
lbctl profiles start Shop
lbctl pages open Shop https://example.com/
lbctl tracer snapshot Shop --text
lbctl profiles stop Shop
```

The service starts by itself when none runs and ends after a quiet period with no running profile and no client
(`service.settings`, `idle_exit_minutes`). Add `--json` to any command to see the API answer as it is.

## With a library

Python ([`clients/python`](../../clients/python/README.md)):

```python
from luzarix_browser import Client

with Client.connect(events=["profile.*", "page.*"]) as browser:
    browser.profiles.create(meta={"name": "Shop"}, device={"generate": {"os": "windows", "country": "DE"}})
    browser.profiles.start(profile="Shop")
    browser.wait_event("profile.state", lambda p: p.get("status") == "running")
    browser.pages.open(profile="Shop", url="https://example.com/")
    print(browser.tracer.snapshot(profile="Shop", format="text")["text"])
    browser.profiles.stop(profile="Shop")
```

Go ([`clients/go`](../../clients/go/README.md)):

```go
client, _ := lb.Connect(ctx, lb.Options{Events: []string{"profile.*"}, StartService: true})
defer client.Close()
_ = client.Call(ctx, lb.MethodProfilesStart, map[string]any{"profile": "Shop"}, nil)
```

Rust ([`clients/rust`](../../clients/rust/README.md)); to show the page inside your own program see
[embedding in Rust](embedding-rust.md):

```rust
let (browser, _events) = luzarix_browser::connect("my-program/1.0", &[]).await?;
browser.raw("profiles.start", serde_json::json!({"profile": "Shop"})).await?;
```

A web page or a program on another computer uses the same API over the network, once you allow it:
[remote access](remote-access.md).

## For an AI agent

[`lb-mcp`](../mcp.md) offers the same as tools: list, start and stop profiles, open a page, read it as text, click and
type by `ref`, take a screenshot.

## What to know first

- A **profile** is a whole browser identity: its fingerprint, its sessions, its proxy. Starting it twice is refused;
  stopping it saves its cookies and storage.
- A **page** is a tab of a running profile (`p1`, `p2`, …). Methods that take `page` use the active tab when it is left
  out.
- An **element** is named by a `ref` from the page model (`f0:n12`, valid while its document lives) or by a query
  (`css`, `xpath`, `text`, `role`). Actions go through native input: the page sees a user.
- Errors carry a `kind` (`not_found`, `conflict`, `force_required`, …). A profile created by another program is changed
  or stopped only with `force`.
- Every call that changes something may carry a `request_id`: a retry with the same id is answered once.
