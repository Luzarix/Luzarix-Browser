# Reading pages

The page model ("tracer") says what a page shows and what can be done on it, frames from other sites and shadow trees
included, without CDP and without running anything in the page's own world. Reference: [`tracer.md`](../reference/tracer.md).

<!-- example: examples/reading_pages.py -->
```python
"""Reading a page: the page model and its text form, queries, element actions, watching, the network log."""

from luzarix_browser import Client

PAGE = "https://example.com/login"

with Client.connect(client="guide/1.0", events=["profile.state", "network.request", "tracer.changed"]) as browser:
    browser.profiles.create(meta={"name": "Reader"})
    browser.profiles.start(profile="Reader")
    browser.wait_event("profile.state", lambda p: p["status"] == "running", timeout=120)

    browser.network.log.subscribe(profile="Reader", enabled=True, url_contains="example.com")
    browser.network.rules.set(profile="Reader", rules=[
        {"url_pattern": "*://ads.example/*", "action": "block"},
    ])
    browser.pages.open(profile="Reader", url=PAGE)
    browser.pages.navigate(profile="Reader", url=PAGE)
    request = browser.wait_event("network.request", timeout=30)
    print("request:", request.params["method"], request.params["url"])

    snapshot = browser.tracer.snapshot(profile="Reader", format="text")
    print(snapshot["text"])

    buttons = browser.tracer.query(profile="Reader", query={"role": {"role": "button", "name": "Sign in"}})
    print("found:", [node["ref"] for node in buttons["nodes"]])
    under = browser.tracer.at_point(profile="Reader", x=800, y=288)
    print("at 800,288:", under["node"]["role"], under["node"]["name"])

    email = {"query": {"css": "#email"}}
    browser.element.type(profile="Reader", element=email, text="ann@example.com", clear=True)
    browser.element.click(profile="Reader", element={"ref": buttons["nodes"][0]["ref"]})

    changes = browser.tracer.diff(profile="Reader", since=snapshot["revision"])
    print("revision:", changes["revision"])
    watch = browser.tracer.watch(profile="Reader", min_interval_ms=500)
    # tracer.changed events arrive from here on, when the page changes.
    browser.tracer.unwatch(profile="Reader", watch=watch["watch"])

    browser.profiles.stop(profile="Reader")
    browser.profiles.delete(profile="Reader")
```

## What to know

- **Snapshot.** `scope`: `interactive` (default), `full`, `text` (only what a person reads). `format: "text"` gives one
  line per element with its `ref`, short enough for a language model. `marks: true` adds a picture of the viewport with
  a box and the `ref` at each element.
- **Refs** (`f0:n12`) live as long as their document. A `query` (`css`, `xpath`, `text`, `role`) finds an element anew;
  a `css` selector does not reach across a shadow root.
- **Element actions** (`element.click`, `type`, `select`, `hover`, `focus`, `scroll_into_view`, `upload`,
  `screenshot`) scroll to the element and use native input. A hidden, covered or disabled element is `not_actionable`;
  `timeout_ms` waits for it.
- **Changes.** `tracer.diff` since a revision; `tracer.watch` sends `tracer.changed` when the page changes.
- **Network.** `network.log.subscribe` sends `network.request` (address, method, status, timing, never bodies);
  `network.rules.set` blocks requests or sets their headers (`*` matches any text). Both are per profile; the log ends
  with your connection.
- **Scripts.** `script.evaluate` runs in an isolated world by default. `world: "main"` is visible to a page that looks.

## Limits

- A password's value is never reported.
- A very large page is cut (`truncated: true`): ask again with a `root`.
- A canvas is a picture: its contents are not in the model.
