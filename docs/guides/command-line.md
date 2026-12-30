# The browser without the manager

For your own programs there is an archive without a window: `Luzarix-Browser-<version>-cli.zip` of the
[latest release](https://github.com/Luzarix/Luzarix-Browser/releases/latest).

| Program | What it does |
|---|---|
| `lbctl.exe` | The command line; every method of the [API](../reference/api.md) people need most |
| `lbd.exe` | The service: profiles, proxies, engines. Started by itself when something needs it |
| `lb-mcp.exe` | The [MCP server](mcp.md) for AI assistants |

The engine is a changed Chromium. It gets a profile's fingerprint and its way to the network from the service, so
starting its `chrome.exe` alone gives no profile.

## First profile

<!-- example: examples/command-line.lbctl -->
```
lbctl profiles create Worker --os windows --country DE
lbctl profiles start Worker --window offscreen --wait
lbctl profiles cdp Worker
lbctl profiles stop Worker
```

The first start downloads the engine, about 210 MB; `lbctl engines install` does it beforehand. `--wait` comes back when
the profile runs, or fails with the reason. `profiles cdp` prints an address for Playwright and
Puppeteer ([what a page can notice](playwright.md#what-a-page-can-notice)):

```python
import subprocess
from playwright.sync_api import sync_playwright

address = subprocess.run(["lbctl", "profiles", "cdp", "Worker"], capture_output=True, text=True, check=True).stdout.strip()
with sync_playwright() as playwright:
    page = playwright.chromium.connect_over_cdp(address).contexts[0].pages[0]
    page.goto("https://example.com/")
```

With `--json` every command prints the answer of the API.

`--proxy socks5://user:pass@host:port` sends a new profile through a proxy, `--tor` through the Tor network, and
`--tor-country DE` lets it leave there in Germany ([what to know](proxies.md#tor-instead-of-a-proxy)). `lbctl tor status`
tells how the program is connected to Tor, `lbctl tor countries` lists the countries, and `lbctl profiles change-exit
Worker` gives the running profile another address.

## With a client library

The libraries for [Python](../../clients/python/README.md), [TypeScript](../../clients/typescript/README.md),
[Go](../../clients/go/README.md) and [Rust](../../clients/rust/README.md) find the copy by the variable `LB_LBD`, the path
of its `lbd.exe`, and start it when it does not run.

## Inside your own product

Unpack the archive into a folder of your product and keep `LICENSE.txt`, `NOTICE.txt` and `THIRD-PARTY.txt`
with it.

- **It is apart from everything else.** While the folder `Luzarix Browser Data` lies beside the programs, the data are in
  it and the copy has a service of its own. An installed Luzarix Browser of the same user is not touched. Whoever has the
  folder can open its profiles ([portable copy](portable.md#where-the-data-are)).
- **Without a download at the user's.** Run `lbctl engines install` once before you pack your product: the engine is then
  in `Luzarix Browser Data\engines`.
- **The engine updates itself**, step by step ([engines](../reference/engines.md#step-by-step)). `lbctl service settings`
  shows the setting `engine_updates`. An old engine is a sign of its own to sites, so leave the updates on or bring a new
  engine with your own ones.
- **The programs do not update themselves.** Unpack a newer archive over them; `lbctl service shutdown` ends the old
  service first. If you deleted `Luzarix Browser Data`, delete it again: the archive brings it back, and with it an empty
  list of profiles.
- **The folder has to be writable** for the user. In `Program Files` it is not: name another place with `LB_DATA_DIR`, and
  a name of its own for the service with `LB_API_ENDPOINT` (`\\.\pipe\<name>`).

The name and the logo of Luzarix are not covered by the licence ([TRADEMARKS.md](../../TRADEMARKS.md)).
