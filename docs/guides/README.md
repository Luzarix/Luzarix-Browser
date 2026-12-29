# Developer guides

For programs that use Luzarix Browser. Each guide starts with an example that runs, followed by the details and the
limits. The complete description of the API is in [`api.md`](../reference/api.md). People who use the manager find
their guide in [First steps](first-steps.md).

| Guide | About |
|---|---|
| [Quick start](quickstart.md) | Make a profile, start it, open and read a page |
| [Without the manager](command-line.md) | The archive with the service and the command line, alone or inside your product |
| [Profiles](profiles.md) | Create, lock values, generate again, keyboards and places |
| [Proxies](proxies.md) | Import, check, rotate, what goes through the proxy, the leak check |
| [Frames](frames.md) | Shared memory, GPU textures, video, the cursor and popups |
| [Input](input.md) | Natural and direct input, keys, input methods, drag, touch |
| [Reading pages](reading-pages.md) | The page model, text form, queries, element actions, the network log |
| [Transfer](transfer.md) | Move a profile to another computer |
| [Extensions](extensions.md) | Install, switch and pin a profile's extensions |
| [Remote access](remote-access.md) | The API for web pages and other computers |
| [Embedding in Rust](embedding-rust.md) | A page's picture inside your own window |
| [Playwright and Puppeteer](playwright.md) | Drive a profile over CDP, and what that costs |
| [MCP server](mcp.md) | Tools for AI assistants |

## Running the examples

The files of [`examples`](examples/) are what the guides show: Python programs that use
[`clients/python`](../../clients/python/README.md) (Python 3.10 or newer, no other packages), lists of `lbctl`
commands, and one program in TypeScript (Node 22.18 or newer).

```
cd service
cargo build --workspace
cd ..
```

Then run a program with `clients/python` on `PYTHONPATH` and `LB_LBD` naming the built `lbd`, for example
`python docs/guides/examples/profiles.py`. A profile needs an engine to start: an installed one, or
`LB_ENGINE_EXECUTABLE`. The tests run every example with the workspace's test engine, which answers like an engine but
draws no real pages; that is why some examples open an address whose page it has a recording of. Point them at your own
pages. The short code of the [Playwright](playwright.md) guide is not among them: it needs Playwright or Puppeteer and a
real engine.
