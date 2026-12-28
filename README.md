<p align="center"><img src="docs/pictures/logo.png" width="112" alt="Luzarix Browser"></p>

<h1 align="center">Luzarix Browser</h1>

<p align="center">
  A browser for many separate identities.<br>
  Every profile is a computer of its own to the sites it visits, and every one can be driven by your programs.
</p>

<p align="center">
  <a href="https://github.com/Luzarix/Luzarix-Browser/releases?q=program&expanded=true"><img alt="Release" src="https://img.shields.io/github/v/release/Luzarix/Luzarix-Browser?include_prereleases&filter=program-*&label=release&color=2f5bff"></a>
  <a href="https://github.com/Luzarix/Luzarix-Browser/actions/workflows/checks.yml"><img alt="Checks" src="https://github.com/Luzarix/Luzarix-Browser/actions/workflows/checks.yml/badge.svg?branch=main"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4">
  <a href="LICENSE"><img alt="Apache-2.0" src="https://img.shields.io/badge/licence-Apache--2.0-6b7280"></a>
</p>

<p align="center">
  <a href="https://github.com/Luzarix/Luzarix-Browser/releases?q=program&expanded=true"><b>Download for Windows</b></a> ·
  <a href="docs/guides/quickstart.md">Quick start</a> ·
  <a href="docs/guides/README.md">Guides</a> ·
  <a href="docs/api.md">API</a> ·
  <a href="docs/privacy.md">Privacy</a>
</p>

<p align="center"><img src="docs/pictures/windows.png" alt="Two profiles on one computer: the same page reads another graphics card, processor, screen, language and time zone in each"></p>

<p align="center"><i>Two profiles on one computer. The page shows what it can read of each.</i></p>

> **This is a preview.** Try it, but keep nothing in it that you cannot lose.

## What it does

- **Every profile is another computer.** Graphics card, processor, memory, screen, fonts, voices, languages and time
  zone fit together as those of a computer that is really sold. Cookies, storage and history are separate.
- **The engine says it, not a script.** The values come from the Chromium engine itself. Frames, workers and HTTP
  headers all give the same answer, and nothing is injected into pages.
- **No noise in the pictures.** Canvas, WebGL and audio are drawn as Chrome draws them. Random changes to them are what
  many sites look for.
- **A proxy for every profile.** HTTP or SOCKS, with UDP for HTTP/3 and WebRTC where the proxy carries it. The proxy is
  checked before you use it, and nothing of the profile goes past it.
- **Made to be automated.** A local API with clients for Python, TypeScript, Go and Rust, Playwright and Puppeteer, and
  an MCP server for AI assistants. Clicks and typing follow a person's pace.
- **Windows or none.** A profile opens in an ordinary window, or runs unseen and sends its picture to your program.
- **Profiles travel.** One encrypted file takes a profile to another computer with its signed-in sites.
- **Yours alone.** No account, no telemetry. [What the program connects to](docs/privacy.md).

## The manager

![The list of profiles with their proxies, two of them running](docs/pictures/profiles.png)

Create profiles, group them, give each a proxy, start and stop them. English and Russian.

![A new profile: every value of its fingerprint can be seen, changed and drawn again](docs/pictures/fingerprint.png)

Every value of a fingerprint can be seen, changed, locked or drawn again. The manager says when two values do not fit
together.

## Install

1. Download `luzarix-browser-<version>-windows-x86_64-setup.exe` from the
   [newest release](https://github.com/Luzarix/Luzarix-Browser/releases?q=program&expanded=true) and run it. It needs no
   administrator rights.
2. Windows warns about an unknown publisher, because the installer has no Microsoft certificate yet. Choose "More info",
   then "Run anyway". Where Smart App Control is on, Windows does not let it start
   ([more about it](docs/installer.md#without-a-certificate)).
3. Open the manager and create a profile. The first start downloads the browser engine, about 210 MB.

Updates come by themselves; Settings has the choice. Removing the program leaves your profiles where they are.

## From a program

```python
from luzarix_browser import Client

with Client.connect(events=["profile.*", "page.*"]) as browser:
    browser.profiles.create(meta={"name": "Shop"}, device={"generate": {"os": "windows", "country": "DE"}})
    browser.profiles.start(profile="Shop")
    browser.wait_event("profile.state", lambda p: p.get("status") == "running", timeout=120)
    browser.pages.open(profile="Shop", url="https://example.com/login")
    print(browser.tracer.snapshot(profile="Shop", format="text")["text"])  # the page as text
    browser.profiles.stop(profile="Shop")
```

The same from the command line: `lbctl profiles create Shop --os windows --country DE`. The clients are in
[`clients/`](clients/); they are not on PyPI or npm yet.

## Benchmarks

Measured on 2026-12-27 on one computer: Windows 11, 6 logical processors, 32 GB of memory, a graphics card with 6 GB
([the whole report](docs/reports/B9-01-release-candidate.md), [how it is measured](docs/performance.md)).

| | Result | Target |
|---|---|---|
| Start of a profile | **0.78 s** (the first one 1.46 s) | 1.2 s |
| Memory of a profile, blank page / a site | **158 / 163 MB** | 180 / 350 MB |
| A click or a key reaches the page (95 of 100) | **3.6 ms** | 4 ms |
| A page read as text (95 of 100) | **12.0 ms** | 50 ms |
| Pictures of a page for your program | **61 a second** | |
| The service while nothing happens | **9.7 MB**, 0 % of the processor | 40 MB, 0.5 % |

Under load, 120 profiles made 3542 visits and 185 restarts, 16 to 20 of them open at once. None crashed, and none came
back with another fingerprint. While other programs kept the whole processor busy, single starts and stops took up to
two minutes. About 40 open profiles fill the 6 GB of the graphics card.

## What detection sites say

New profiles behind home connections, compared with genuine Google Chrome on the same computer
([the whole report](docs/reports/B9-05-detection-sites.md)). Tested on 2026-12-26 with an earlier build of the same
Chromium version.

| Service | A profile | Genuine Chrome |
|---|---|---|
| anti.bot | anti-detect 0, automation 0 | the same |
| CreepJS | 0 % headless, 0 % stealth | the same |
| BrowserScan | 100 % | 100 % |
| Pixelscan | consistent, no masking | the same |
| iphey | trustworthy, 100 of 100 | the same |
| Fingerprint | Chrome, not a bot, no tampering | the same |
| reCAPTCHA v3 | 0.9 | 0.9 |

No browser hides what a proxy is: a site that knows the address from a list of proxies says so. Fingerprint also took
some of the profiles for one visitor; the generator was changed for that, and the test behind several addresses is still
to be repeated.

## How it is built

```mermaid
flowchart LR
  manager[Manager] --> service
  cli[lbctl] --> service
  clients[Your programs] --> service
  assistants[AI assistants, MCP] --> service
  service["Service lbd<br>profiles, proxies, engines"] --> a[Engine of profile A]
  service --> b[Engine of profile B]
  a --> pa[Proxy A] --> sites((Sites))
  b --> pb[Proxy B] --> sites
```

The engine is Chromium, based on [ungoogled-chromium](https://github.com/ungoogled-software/ungoogled-chromium), with a
series of patches and a component of our own. The service is written in Rust, the manager with Tauri. Before a new
Chromium version reaches profiles, it is compared with the last one, line by line and beside Google's own Chrome
([ADR 0019](docs/adr/0019-a-new-chrome-is-compared-before-it-reaches-profiles.md)).

## Documentation

| To | Read |
|---|---|
| start with the API | [Quick start](docs/guides/quickstart.md), [API reference](docs/api.md) |
| set up profiles and proxies | [Profiles](docs/guides/profiles.md), [Proxies](docs/guides/proxies.md), [Transfer](docs/guides/transfer.md), [Extensions](docs/guides/extensions.md) |
| automate pages | [Reading pages](docs/guides/reading-pages.md), [Input](docs/guides/input.md), [Playwright and Puppeteer](docs/guides/playwright.md) |
| connect an AI assistant | [MCP server](docs/mcp.md) |
| show a profile in your own program | [Frames](docs/guides/frames.md), [Embedding in Rust](docs/guides/embedding-rust.md), [Remote access](docs/guides/remote-access.md) |
| know what a site can read | [Fingerprint surfaces](docs/surfaces.md), [Decisions](docs/adr/README.md) |
| know about updates and privacy | [Installer and updates](docs/installer.md), [Engines](docs/engines.md), [Privacy](docs/privacy.md) |

## Known limits

- Windows only. macOS comes later.
- The installer is not signed for Windows yet.
- A profile claims no more than your computer has: no more processors, and a graphics card of the same family.
- A profile without a proxy shows the address of your own computer.
- A profile with a screen larger than your monitor, chosen by you or brought from another computer, shows sites the size
  of your monitor when its window is maximised or in fullscreen.

## Build it

The service and the command line need [rustup](https://rustup.rs) and Visual Studio Build Tools with the Windows SDK:

```
cd service
cargo build --workspace
```

`powershell -NoProfile -File ci/check.ps1` runs all local checks. The engine is built on GitHub
([docs/ci.md](docs/ci.md)).

| Folder | Holds |
|---|---|
| `engine/` | the Chromium patches and our component; Chromium's own sources are never committed |
| `service/` | `lbd`, `lbctl`, `lb-mcp` and their crates |
| `apps/` | the manager |
| `clients/` | client libraries and examples |
| `docs/` | contracts, guides, decisions, reports |
| `tools/`, `ci/` | benchmarks, detection checks, local checks and workflows |

Found a problem? [Open an issue](https://github.com/Luzarix/Luzarix-Browser/issues). Do not post passwords, proxies or
profile files there.

## Licence

Apache-2.0 for this repository's code ([LICENSE](LICENSE)). The patches to Chromium are BSD-3-Clause, Chromium's own
licence. Third-party notices: [NOTICE](NOTICE). The Luzarix name and logo are not licensed:
[TRADEMARKS.md](TRADEMARKS.md).

Luzarix Browser is not made or endorsed by Google. You are responsible for following the rules of the sites you visit
and the laws that apply to you.
