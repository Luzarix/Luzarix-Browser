<p align="center"><img src="docs/pictures/logo.png" width="104" alt="Luzarix Browser"></p>

<h1 align="center">Luzarix Browser</h1>

<p align="center">
  <b>Free, open-source antidetect browser for Windows.</b><br>
  Many browser profiles on one computer, each with its own fingerprint, cookies and proxy.
</p>

<p align="center">
  <a href="https://github.com/Luzarix/Luzarix-Browser/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/Luzarix/Luzarix-Browser?style=flat-square&label=release&color=2f5bff"></a>
  <a href="https://github.com/Luzarix/Luzarix-Browser/actions/workflows/checks.yml"><img alt="Checks" src="https://img.shields.io/github/actions/workflow/status/Luzarix/Luzarix-Browser/checks.yml?branch=main&style=flat-square&label=checks"></a>
  <a href="engine/CHROMIUM_VERSION"><img alt="Version of Chromium" src="https://img.shields.io/badge/dynamic/regex?url=https%3A%2F%2Fraw.githubusercontent.com%2FLuzarix%2FLuzarix-Browser%2Fmain%2Fengine%2FCHROMIUM_VERSION&search=%5E%5Cd%2B&label=Chromium&style=flat-square&color=4c8bf5"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4?style=flat-square">
  <a href="LICENSE"><img alt="Apache-2.0" src="https://img.shields.io/badge/licence-Apache--2.0-6b7280?style=flat-square"></a>
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#install">Install</a> ·
  <a href="#automation">Automation</a> ·
  <a href="#test-results">Test results</a> ·
  <a href="#questions">Questions</a> ·
  <a href="docs/README.md">Documentation</a> ·
  <a href="CHANGELOG.md">What is new</a>
</p>

<p align="center">
  <a href="https://github.com/Luzarix/Luzarix-Browser/releases/latest"><img alt="Download for Windows" src="https://img.shields.io/badge/Download%20for%20Windows-2f5bff?style=for-the-badge"></a>
</p>

<p align="center"><img src="docs/pictures/hero.png" alt="The manager with profiles in folders, in front of two running profiles"></p>

For people who work with several accounts, check ads and prices in other countries, test sites or collect data.

<table>
  <tr>
    <td width="33%" valign="top"><b>A whole device</b><br>Graphics card, processor, screen, fonts, voices, languages and time zone come from one device model, so they match each other.</td>
    <td width="33%" valign="top"><b>Changed in the engine</b><br>The values are set inside Chromium. Frames, workers and HTTP headers report the same, and no scripts are added to pages.</td>
    <td width="33%" valign="top"><b>No added noise</b><br>Canvas, WebGL and audio are rendered as in Chrome. Many sites test for noise.</td>
  </tr>
  <tr>
    <td valign="top"><b>Nothing past the proxy</b><br>Pages, WebRTC and DNS leave through the profile's proxy or through Tor. If it fails, the profile does not connect directly.</td>
    <td valign="top"><b>Ready for automation</b><br>Python, TypeScript, Go and Rust, Playwright and Puppeteer, a command line and an MCP server.</td>
    <td valign="top"><b>Open and local</b><br>No account, no telemetry, no paid plan. The manager, the service and the engine's patches are in this repository.</td>
  </tr>
</table>

## What a site sees

Two profiles on one computer open the same page. This is what the page reads
([picture](docs/pictures/windows.png)):

| | Profile 1 | Profile 2 |
|---|---|---|
| Graphics card | NVIDIA GeForce GTX 1650 SUPER | NVIDIA GeForce GTX 1660 SUPER |
| Processor | 6 threads | 4 threads |
| Screen | 1920 × 1080 | 1536 × 864, scale 1.25 |
| Languages | German, English | French, English |
| Time zone | Europe/Berlin | Europe/Paris |
| Automation (`navigator.webdriver`) | false | false |

## Features

| Area | What you get |
|---|---|
| **Profiles** | Folders with colours, search, many profiles created or started at once. Cookies, storage and history are separate |
| **Fingerprint** | Look at every value, change it, lock it or generate it again. The manager warns when two values do not fit together |
| **Proxies** | HTTP, HTTPS, SOCKS4 and SOCKS5. Paste a list; a check shows the address, country, delay and UDP support |
| **Tor** | A profile without a proxy can go through the Tor network and leave it in a country of your choice |
| **HTTP/3 and WebRTC** | They work through SOCKS5 proxies that carry UDP. With other proxies the browser uses TCP, like Chrome in such a network |
| **Extensions** | For each profile, from the Chrome Web Store, a file or a folder |
| **Background mode** | A profile runs in a window, or without one while its picture is streamed to your program |
| **Transfer** | Profiles move to another computer in an encrypted file, with their signed-in sites |
| **Updates** | The program and the engine update themselves. A running profile is not interrupted |

<table>
  <tr>
    <td width="50%"><img src="docs/pictures/new-profile.png" alt="A new profile that goes through Tor and leaves it in Germany"></td>
    <td width="50%"><img src="docs/pictures/fingerprint.png" alt="The values of a new profile's fingerprint"></td>
  </tr>
  <tr>
    <td align="center"><i>A new profile: direct, through a proxy or through Tor</i></td>
    <td align="center"><i>Every value of its fingerprint can be changed or locked</i></td>
  </tr>
</table>

## Install

Take one file from the [latest release](https://github.com/Luzarix/Luzarix-Browser/releases/latest):

| File | For |
|---|---|
| `…-setup.exe` | Most people. Installs for the current user, without administrator rights |
| `…-portable.zip` | A folder or a USB stick. Profiles and settings stay in the folder ([guide](docs/guides/portable.md)) |
| `…-cli.zip` | Developers. The service, the command line and the MCP server without the manager ([guide](docs/guides/command-line.md)) |

1. Run the installer, or unpack the archive and open `Luzarix Browser.exe`.
2. Choose **New profile**, give it a name and, if you have one, a proxy.
3. Start the profile. The first start downloads the browser engine, about 210 MB.

> [!NOTE]
> Windows warns about an unknown publisher, because the installer is not signed yet: choose **More info**, then **Run
> anyway**. If Smart App Control is on, Windows blocks the installer
> ([details](docs/guides/first-steps.md#install)).

These first versions are a preview. Keep a copy of anything important that you store in a profile.
[First steps](docs/guides/first-steps.md) explains proxies, folders and moving to another computer.

## Automation

The manager, your programs and AI assistants work with the same profiles through a service on your computer.

| Way | For |
|---|---|
| [Client libraries](docs/guides/quickstart.md) | Python, TypeScript, Go and Rust. Mouse and keyboard input is native and has human timing |
| [Playwright and Puppeteer](docs/guides/playwright.md) | Your existing scripts, connected to a running profile |
| [Command line](docs/guides/command-line.md) | `lbctl` for scripts and servers |
| [MCP server](docs/guides/mcp.md) | `lb-mcp` for AI assistants |

```
pip install "git+https://github.com/Luzarix/Luzarix-Browser#subdirectory=clients/python"
```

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

<details>
<summary><b>Playwright</b></summary>

```python
from luzarix_browser import Client
from playwright.sync_api import sync_playwright

with Client.connect(events=["profile.state"]) as browser, sync_playwright() as playwright:
    browser.profiles.start(profile="Shop")
    browser.wait_event("profile.state", lambda p: p.get("status") == "running", timeout=120)
    url = browser.automation.cdp.enable(profile="Shop")["ws_url"]
    page = playwright.chromium.connect_over_cdp(url).contexts[0].pages[0]
    page.goto("https://example.com/")
```

</details>

<details>
<summary><b>TypeScript</b></summary>

```ts
import { Client } from '@luzarix/browser';

const browser = await Client.connect({ events: ['profile.*', 'page.*'] });
await browser.api.profiles.start({ profile: 'Shop' });
await browser.waitEvent('profile.state', (p) => p.status === 'running');
await browser.api.pages.open({ profile: 'Shop', url: 'https://example.com/' });
await browser.close();
```

The library is in [`clients/typescript`](clients/typescript) and not on npm yet.

</details>

<details>
<summary><b>Command line</b></summary>

```
lbctl profiles create Shop --os windows --country DE --proxy socks5://user:pass@host:port
lbctl profiles start Shop --wait
lbctl pages open Shop https://example.com/
lbctl profiles stop Shop
```

</details>

<details>
<summary><b>MCP server</b></summary>

```json
{
  "mcpServers": {
    "luzarix-browser": { "command": "lb-mcp" }
  }
}
```

`lb-mcp` lies beside the program; use its full path when the folder is not on your PATH.

</details>

Every method and event is described in the [API reference](docs/reference/api.md).

## Test results

New profiles behind residential proxies, compared with Google Chrome on the same computer
([report](docs/development/reports/detection-sites.md)):

| Service | Profile | Google Chrome |
|---|---|---|
| anti.bot | anti-detect 0 | anti-detect 0 |
| BrowserScan | 100 % | 100 % |
| CreepJS | 0 % headless, 0 % stealth | same |
| Fingerprint | Chrome, not a bot, no tampering | same |
| iphey | trustworthy, 100 of 100 | same |
| Pixelscan | consistent, no masking | same |
| reCAPTCHA v3 | 0.9 | 0.9 |

Tested on 2026-12-26 with an earlier build of the same Chromium version; anti.bot on 2026-12-28 with a newer one and
without a proxy. What the tests also showed:

- A site that has the proxy's address on a list still recognises the proxy.
- Fingerprint counted some of the test profiles as one visitor. The generator has been changed since, but the test behind
  several addresses has not been repeated yet.
- One part of anti.bot's page, "Surface Collection", gave no result for the profiles; with Google Chrome it was missing
  in one of six visits.

GitHub Actions builds every engine from this repository and tests
[43 fingerprint surfaces](docs/reference/surfaces.md), in the page itself, in frames and in workers.

## How it works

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
our patches and an additional component. The service is written in Rust, the manager with Tauri. Before profiles get a
new Chromium version, it is compared with the previous one and with Google Chrome
([ADR 0019](docs/development/adr/0019-a-new-chrome-is-compared-before-it-reaches-profiles.md)).

<details>
<summary><b>Folders of the repository</b></summary>

| Folder | Contents |
|---|---|
| [`apps/manager`](apps/manager) | The desktop manager |
| [`service`](service) | The service `lbd`, the command line `lbctl`, the MCP server and their crates |
| [`engine`](engine) | Patches for Chromium, our component and the build scripts; Chromium itself is not in the repository |
| [`clients`](clients) | Client libraries for Python, TypeScript, Go and Rust |
| [`docs`](docs/README.md) | Guides, reference and development documents |
| [`tools`](tools), [`ci`](ci) | Benchmarks, detection tests, repository checks |

</details>

## Questions

<details>
<summary><b>Is it really free?</b></summary>

Yes. The code is under Apache-2.0. There is no account, no paid plan and no limit on the number of profiles.

</details>

<details>
<summary><b>Do I need a proxy?</b></summary>

The program works without one, but then every profile shows sites the address of your computer, and profiles behind one
address can be recognised as one person's. Give each profile a proxy of its own, from any provider.

</details>

<details>
<summary><b>Can sites still recognise a profile?</b></summary>

Nobody can rule that out. The results above are those of public test pages on the days named; a site can use other
methods, and the address and what you do on a site count too.

</details>

<details>
<summary><b>Where are my profiles?</b></summary>

On your computer, in `%LOCALAPPDATA%\Luzarix Browser`, or in the folder of the portable version. The project has no server.
[Privacy](docs/privacy.md) lists every connection the program makes by itself.

</details>

<details>
<summary><b>Is there a version for macOS or Linux?</b></summary>

Not now. macOS is planned.

</details>

<details>
<summary><b>Can I use it in my own product?</b></summary>

Yes, the `…-cli.zip` is made for that ([guide](docs/guides/command-line.md#inside-your-own-product)). A product of your own
needs its own name and icons ([TRADEMARKS.md](TRADEMARKS.md)).

</details>

## Known limits

- A profile cannot claim more than the computer has: not more processors, and a graphics card of the same family.
- Tor is slower than a proxy, and sites can see that an address belongs to it. Some ask for a captcha or refuse.
- If a profile's screen is larger than your monitor, sites see the size of the monitor while the window is maximised or
  in fullscreen. This happens only when you choose such a screen or import the profile from another computer.

## Contributing

Ideas and problems are welcome in the [issues](https://github.com/Luzarix/Luzarix-Browser/issues); please leave out
passwords, proxies and profile files. Security problems are reported privately: [SECURITY.md](SECURITY.md).
[CONTRIBUTING.md](CONTRIBUTING.md) describes the build, the checks and the rules of the code.

If the project is useful to you, a star helps other people find it.

## Licence

The code is licensed under Apache-2.0 ([LICENSE](LICENSE)), the patches to Chromium under BSD-3-Clause like Chromium
itself. Third-party notices are in [NOTICE](NOTICE). The Luzarix name and logo are not covered by the licence
([TRADEMARKS.md](TRADEMARKS.md)).

Luzarix Browser is not made or endorsed by Google or The Tor Project. You are responsible for following the law and the
rules of the sites you visit.
