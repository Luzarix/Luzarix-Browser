<p align="center"><img src="docs/pictures/logo.png" width="112" alt="Luzarix Browser"></p>

<h1 align="center">Luzarix Browser</h1>

<p align="center">
  Open-source antidetect browser for Windows.<br>
  Isolated profiles with their own fingerprint, cookies and proxy, a desktop manager and a local API.
</p>

<p align="center">
  <a href="https://github.com/Luzarix/Luzarix-Browser/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/Luzarix/Luzarix-Browser?label=release&color=2f5bff"></a>
  <a href="https://github.com/Luzarix/Luzarix-Browser/actions/workflows/checks.yml"><img alt="Checks" src="https://github.com/Luzarix/Luzarix-Browser/actions/workflows/checks.yml/badge.svg?branch=main"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4">
  <a href="LICENSE"><img alt="Apache-2.0" src="https://img.shields.io/badge/licence-Apache--2.0-6b7280"></a>
</p>

<p align="center">
  <a href="https://github.com/Luzarix/Luzarix-Browser/releases/latest"><b>Download for Windows</b></a> ·
  <a href="docs/guides/first-steps.md">First steps</a> ·
  <a href="CHANGELOG.md">What is new</a> ·
  <a href="docs/README.md">Documentation</a> ·
  <a href="docs/reference/api.md">API</a> ·
  <a href="docs/privacy.md">Privacy</a>
</p>

<p align="center"><img src="docs/pictures/windows.png" alt="Two profiles on one computer: the same page reads another graphics card, processor, screen, language and time zone in each"></p>

<p align="center"><i>Two profiles on one computer. The page lists what it can read in each of them.</i></p>

> These first versions are a preview. Keep a copy of anything important that you store in a profile.

## Features

- **A fingerprint per profile.** Graphics card, processor, memory, screen, fonts, voices, languages and time zone come
  from one device model, so the values match each other. Cookies, storage and history are separate.
- **Changes in the engine.** The values are set in Chromium itself. Frames, workers and HTTP headers report the same,
  and no scripts are added to pages.
- **No noise in canvas, WebGL and audio.** They are rendered as in Chrome. Added noise is something many sites test for.
- **A proxy per profile.** HTTP and SOCKS, with UDP for HTTP/3 and WebRTC if the proxy supports it. The manager checks a
  proxy before use, and a profile never connects around its proxy.
- **Automation.** A local API with clients for Python, TypeScript, Go and Rust, support for Playwright and Puppeteer,
  and an MCP server. Mouse and keyboard input is native and has human timing.
- **Background mode.** A profile opens in a window, or runs without one and streams its picture to your program.
- **Transfer.** Profiles with their signed-in sites are exported to an encrypted file and imported on another computer.
- **Local data.** There is no account and no telemetry. [What the program connects to](docs/privacy.md).

## The manager

![The list of profiles with their proxies, two of them running](docs/pictures/profiles.png)

Profiles are created, grouped, started and stopped here. The interface is in English and Russian.

![A new profile with the values of its fingerprint](docs/pictures/fingerprint.png)

Every value of a fingerprint can be viewed, changed, locked or generated again. The manager warns when two values do not
fit together.

## Install

1. Download `Luzarix-Browser-<version>-setup.exe` from the
   [latest release](https://github.com/Luzarix/Luzarix-Browser/releases/latest) and run it. Administrator rights are not
   needed.
2. Windows shows a warning about an unknown publisher, because the installer is not signed with a Microsoft-trusted
   certificate yet. Choose "More info", then "Run anyway". With Smart App Control switched on, Windows blocks the
   installer ([details](docs/guides/first-steps.md#install)).
3. Open the manager and create a profile. The browser engine, about 210 MB, is downloaded on the first start.

The program and the engine update themselves; Settings has the options. Uninstalling keeps your profiles.

## Use it from a program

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

On the command line: `lbctl profiles create Shop --os windows --country DE`. The client libraries are in
[`clients/`](clients/); they are not published on PyPI or npm yet. The [quick start](docs/guides/quickstart.md) has
examples in Go and Rust.

## Performance

Measured on 2026-12-27 on Windows 11 with 6 logical processors, 32 GB of memory and a graphics card with 6 GB
([report](docs/development/reports/release-candidate.md), [method](docs/development/performance.md)).

| | Result | Target |
|---|---|---|
| Start of a profile | 0.78 s (first start 1.46 s) | 1.2 s |
| Memory of a profile: blank page / a site | 158 / 163 MB | 180 / 350 MB |
| Click or key to the page, 95th percentile | 3.6 ms | 4 ms |
| Reading a page as text, 95th percentile | 12.0 ms | 50 ms |
| Page picture for your program | 61 frames a second | |
| The service when idle | 9.7 MB, 0 % CPU | 40 MB, 0.5 % |

Load test: 120 profiles, 16 to 20 open at a time, 3542 visits and 185 restarts. No crashes, and no profile came back
with a changed fingerprint. While other programs used the whole processor, single starts and stops took up to two
minutes. About 40 open profiles fill 6 GB of graphics memory.

## Detection tests

New profiles behind residential proxies, compared with Google Chrome on the same computer. Tested on 2026-12-26 with an
earlier build of the same Chromium version ([report](docs/development/reports/detection-sites.md)).

| Service | Profile | Google Chrome |
|---|---|---|
| anti.bot, 2026-12-28 | anti-detect 0 (version 0.1.0: 90) | anti-detect 0 |
| CreepJS | 0 % headless, 0 % stealth | same |
| BrowserScan | 100 % | 100 % |
| Pixelscan | consistent, no masking | same |
| iphey | trustworthy, 100 of 100 | same |
| Fingerprint | Chrome, not a bot, no tampering | same |
| reCAPTCHA v3 | 0.9 | 0.9 |

anti.bot recognised version 0.1.0: the site has the browser write a request for a protected video, and that request
carried no signature of Google. Since 0.1.1 the browser writes such a request only for a video that is there to be
played, and anti-detect was 0 in four of four visits. One part of the site's page, "Surface Collection", gave no result
in these visits; with Google Chrome it was missing in one of six.

Two more limits: a site that has the proxy's address on a list still recognises the proxy, and Fingerprint counted some
of the test profiles as one visitor. The generator has been changed since, but the test behind several addresses has not
been repeated yet.

## Architecture

```mermaid
flowchart LR
  manager[Manager] --> service
  cli[lbctl] --> service
  clients[Your programs] --> service
  mcp[MCP server] --> service
  service["Service lbd<br>profiles, proxies, engines"] --> a[Engine of profile A]
  service --> b[Engine of profile B]
  a --> pa[Proxy A] --> sites((Sites))
  b --> pb[Proxy B] --> sites
```

The engine is Chromium, based on [ungoogled-chromium](https://github.com/ungoogled-software/ungoogled-chromium), with
our patches and an additional component. The service is written in Rust and the manager with Tauri. Before profiles get
a new Chromium version, it is compared with the previous one and with Google Chrome
([ADR 0019](docs/development/adr/0019-a-new-chrome-is-compared-before-it-reaches-profiles.md)).

| Folder | Contents |
|---|---|
| [`apps/manager`](apps/manager) | The desktop manager |
| [`service`](service) | The service `lbd`, the command line `lbctl`, the MCP server and their crates |
| [`engine`](engine) | Patches for Chromium, our component and the build scripts; Chromium itself is not in the repository |
| [`clients`](clients) | Client libraries for Python, TypeScript, Go and Rust |
| [`docs`](docs/README.md) | Guides, reference and development documents |
| [`tools`](tools), [`ci`](ci) | Benchmarks, detection tests, repository checks |

## Known limitations

- Windows only. macOS is planned.
- The installer is not signed yet.
- A profile cannot claim more than the computer has: not more processors, and a graphics card of the same family.
- A profile without a proxy uses the address of your computer.
- If a profile's screen is larger than your monitor, sites see the size of the monitor while the window is maximised or
  in fullscreen. This happens only when you choose such a screen or import the profile from another computer.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) describes the build, the checks and the rules of the code. Report problems in the
[issues](https://github.com/Luzarix/Luzarix-Browser/issues), without passwords, proxies or profile files. Security
problems are reported privately: [SECURITY.md](SECURITY.md).

## Licence

The code is licensed under Apache-2.0 ([LICENSE](LICENSE)), the patches to Chromium under BSD-3-Clause like Chromium
itself. Third-party notices are in [NOTICE](NOTICE). The Luzarix name and logo are not covered by the licence
([TRADEMARKS.md](TRADEMARKS.md)).

Luzarix Browser is not made or endorsed by Google. You are responsible for following the law and the rules of the sites
you visit.
