# Developer guides

Short pages for a program that uses Luzarix Browser. Each starts with an example that runs, then says what to know and
where it stops. The full reference is in [`docs/`](../), beginning with the API, [`api.md`](../api.md).

| Guide | About |
|---|---|
| [Quick start](quickstart.md) | Make a profile, start it, open and read a page |
| [Profiles](profiles.md) | Create, lock values, generate again, keyboards and places |
| [Proxies](proxies.md) | Import, check, rotate, what goes through the proxy, the leak check |
| [Frames](frames.md) | Shared memory, GPU textures, video, the cursor and popups |
| [Input](input.md) | Natural and direct input, keys, input methods, drag, touch |
| [Reading pages](reading-pages.md) | The page model, text form, queries, element actions, the network log |
| [Transfer](transfer.md) | Move a profile to another computer |
| [Embedding in Rust](embedding-rust.md) | A page's picture inside your own window |
| [Playwright and Puppeteer](playwright.md) | Drive a profile over CDP, and what that costs |
| [MCP server](../mcp.md) | Tools for AI agents |

<!-- Extensions: the guide is added here once the feature is merged. -->
<!-- Network access to the API: the guide is added here once the feature is merged. -->

## Running the examples

The examples are Python files in [`examples/`](examples/) that use the library in
[`clients/python`](../../clients/python/README.md) (Python 3.10 or newer, no other packages):

```
cd service
cargo build --workspace
cd ..
```

Then run one with `clients/python` on `PYTHONPATH` and `LB_LBD` naming the built `lbd`, for example
`python docs/guides/examples/profiles.py`. A profile needs an engine to start: an installed one, or
`LB_ENGINE_EXECUTABLE`. The tests run every example with the workspace's test engine, which answers like an engine but
draws no real pages; that is why some examples open an address whose page it has a recording of. Point them at your own
pages.
