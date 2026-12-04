# A-07 — Inventory of open patches

| | |
|---|---|
| Question | Which open patches of other Chromium-based anti-detect browsers can we take, for which surface, under which licence, and how good are they? |
| Method | Shallow clones of the three projects at pinned commits; every patch summarised by script (touched Chromium files, lines added and removed, files created); licences read from the repositories' own files; key patches read in full (delivery, profile key, WebRTC, SOCKS5, TLS, math). No build needed. |
| Date | 2026-12-04 |
| Verdict | **go** — every row of [`../surfaces.md`](../surfaces.md) has a chosen source (table at the end); no copyleft code enters the series. |

## Sources

| Project | Commit (date) | Chromium | Licence of the patches | Evidence |
|---|---|---|---|---|
| Fury `furyteamtop/fury-antidetect-browser` | `53f7807cb762ff56aa787163de7e111c5c2a2241` (2026-12-04) | 158.0.8127.89 (`core/CHROMIUM_VERSION`) | BSD-3-Clause for `core/patches/` (the application is AGPL-3.0 and stays untouched) | [`core/patches/LICENSE`](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/LICENSE), [`NOTICE`](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/NOTICE) §2 |
| Clearcote `clearcotelabs/clearcote-browser` | `9f7a74e932309e46f38a6f421f73cc49161eb42d` (2026-12-04) | 151.0.7922.108 (`UPSTREAM_REVISION`) | BSD-3-Clause (repository; the "licensed" build's closed patches are not in it) | [`LICENSE`](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/LICENSE), [`CREDITS.md`](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/CREDITS.md) |
| fingerprint-chromium `adryfish/fingerprint-chromium` | tag `148.0.7778.215` = `13b89eae304123f0710f2d33fd0816a2f61d7ffc` (2026-09-27) | 148 (sources of 150 not published yet: released with the next version) | BSD-3-Clause (ungoogled-chromium fork) | [`LICENSE`](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/LICENSE), `patches/extra/fingerprint/` |
| Bromite patches inside fingerprint-chromium | same tag | — | GPL-3.0 (Bromite project) | `patches/extra/bromite/` — **excluded** |

Fury's patches are on our Chromium (158.0.8127.89 vs 158.0.8127.107): most will apply with small offsets. Clearcote
needs a rebase from 151, fingerprint-chromium from 148 — they serve as references, not as bases.

## Findings

1. **Delivery decides the port.** Fury reads one JSON per browser process (file descriptor, then read-only shared
   memory to every child, before the first isolate); Clearcote and fingerprint-chromium read command-line switches
   (`--fingerprint*`), visible to any process listing. Our model is per `BrowserContext` (several profiles share a
   host in the pooled mode, ADR 0001 pending): every ported patch keeps its *reading points* and replaces the
   *source of values* with our device model (`lbp/1`, delivered over Mojo at renderer init; WU-A-06). Fury's two
   rules carry over: each isolate is configured before the page's first script, and a mismatch is fatal rather than
   silently stock.
2. **Values are never copied.** GPU, font and voice tables in these patches (Clearcote 070, fingerprint-chromium
   011) have unclear provenance; our values come from our own catalogue (§5.3). The patches give the reading
   points and the shape of coherence checks.
3. **Excluded by rule.** Clearcote 210 changes the TLS ClientHello — our TLS, HTTP/2 and HTTP/3 stay Chrome's own
   (row 29). The two Bromite patches are GPL-3.0. Fury's application (AGPL) and Clearcote's AI agent are not read
   for code.
4. **Not engine work for us.** SOCKS5 authentication and UDP ASSOCIATE in the engine (Clearcote 963, 973, 978, 984):
   the engine talks only to our gateway, which handles upstream proxies in Rust (B3); Clearcote 973 is a good
   RFC 1928 reference for it. Mobile mode (Fury 0130–0136) is outside the product.
5. **New facts for the plan.** Since Chrome 148 `Math.tanh` reads the host libm (Clearcote 965): bit-exact results
   differ between OS hosts — relevant only for cross-OS models (stage E). Fury 0071 (synthetic WebRTC candidates with
   no UDP) is the fallback if the UDP relay of §6.3 fails. Fury 0123 suggests a register row for Chrome's built-in AI
   APIs' availability.
6. **Profile key.** Fury 0110 (key provider of highest precedence, platform providers kept below) is the base for
   A-04's per-profile key; Clearcote 964 (caller secret, nothing on disk) is the second reference.

Verdicts: **port** — logic taken into our series with attribution (`NOTICE`, patch header), delivery replaced, test
per surface (import rule, plan §2.2); **reference** — compared while writing our own; **ideas** — read only;
**skip** — not needed; **excluded** — licence or plan rule. "Row" is the row of the surface register.

## Patches

### Fury (49 patches)

| Patch | Size | Chromium areas | Row | Verdict | Notes |
|---|---|---|---|---|---|
| [0001-fp-config-plumbing](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0001-fp-config-plumbing.patch) | +818 / −0 | `components/fury`, `content/app`, `content/browser`, `content/public`, `third_party/blink` | all | ideas | process-wide JSON over an fd + read-only shared memory; we deliver the model per `BrowserContext` (pooled hosts). Keep their rules: every isolate configured before the first script, fatal on a mismatch |
| [0010-navigator-basic](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0010-navigator-basic.patch) | +83 / −1 | `net`, `third_party/blink` | 1 | port | UA string + `User-Agent` header from one value |
| [0011-navigator-ua-data](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0011-navigator-ua-data.patch) | +93 / −0 | `components/embedder_support` | 2 | port | `UserAgentMetadata` in `user_agent_utils` |
| [0012-navigator-hardware](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0012-navigator-hardware.patch) | +16 / −0 | `third_party/blink` | 3 | port | 16 lines |
| [0020-screen-window](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0020-screen-window.patch) | +181 / −5 | `content/browser`, `third_party/blink` | 4 | reference | our screen comes from the offscreen window host (A-01); useful for the visible-mode `ScreenInfo` override |
| [0021-scrollbar-width](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0021-scrollbar-width.patch) | +123 / −0 | `third_party/blink` | 25 | port | scrollbar width by OS |
| [0030-canvas-noise](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0030-canvas-noise.patch) | +548 / −0 | `third_party/blink` | 10 | port | deterministic noise on every readback path incl. async blobs; compare with Brave's idea |
| [0031-webgl-params](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0031-webgl-params.patch) | +309 / −0 | `third_party/blink` | 8 | port | all `getParameter` values in one place; values from our catalogue |
| [0032-webgpu-adapter](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0032-webgpu-adapter.patch) | +89 / −5 | `third_party/blink` | 9 | port | `GPUAdapterInfo` |
| [0033-client-rects](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0033-client-rects.patch) | +68 / −0 | `third_party/blink` | 13 | reference | fingerprint-chromium 014 is the base |
| [0040-audio-noise](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0040-audio-noise.patch) | +97 / −0 | `third_party/blink` | 11 | port |  |
| [0041-speech-voices](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0041-speech-voices.patch) | +117 / −0 | `third_party/blink` | 14 | port | voice list from the model, `speak()` on a host voice |
| [0042-network-speech-voices](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0042-network-speech-voices.patch) | +5 / −2 | `chrome/browser` | 14 | reference | network voices off |
| [0050-font-fallback-filter](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0050-font-fallback-filter.patch) | +195 / −1 | `third_party/blink` | 12 | port | fallback filter |
| [0051-font-platform-filter](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0051-font-platform-filter.patch) | +25 / −10 | `third_party/blink` | 12 | port | platform font filter |
| [0052-font-access-filter](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0052-font-access-filter.patch) | +50 / −2 | `third_party/blink` | 12 | port | `queryLocalFonts()` |
| [0060-media-devices](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0060-media-devices.patch) | +38 / −0 | `third_party/blink` | 15 | port |  |
| [0063-cdm-storage-id-without-rlz](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0063-cdm-storage-id-without-rlz.patch) | +7 / −2 | `chrome/browser` | 17 | ideas | EME stays a known gap (§16.4) |
| [0064-no-widevine-signing](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0064-no-widevine-signing.patch) | +6 / −1 | `third_party/widevine` | 17 | ideas |  |
| [0065-mac-cdm-plugin-helper](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0065-mac-cdm-plugin-helper.patch) | +51 / −0 | `chrome/app`, `chrome/installer`, `content/browser`, `content/public` | 17 | ideas | macOS (stage E) |
| [0070-webrtc-policy](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0070-webrtc-policy.patch) | +70 / −0 | `chrome/browser` | 18 | port | IP handling policy |
| [0071-webrtc-synthetic-candidates](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0071-webrtc-synthetic-candidates.patch) | +261 / −0 | `third_party/blink`, `third_party/webrtc` | 18 | ideas | fake host/srflx candidates without UDP; our plan relays UDP (§6.3) — this is the fallback if the relay fails |
| [0080-timezone-icu](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0080-timezone-icu.patch) | +35 / −0 | `third_party/blink` | 5 | reference | we use the native `TimeZoneController` override |
| [0081-intl-locale](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0081-intl-locale.patch) | +58 / −0 | `third_party/blink` | 6 | reference | native `LocaleController` |
| [0082-geolocation](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0082-geolocation.patch) | +363 / −0 | `chrome/browser`, `components/fury` | 7 | port | own location provider in the browser process |
| [0090-permissions-consistency](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0090-permissions-consistency.patch) | +115 / −0 | `third_party/blink` | 26 | port | default states as Chrome |
| [0110-os-crypt-key](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0110-os-crypt-key.patch) | +342 / −0 | `chrome/browser`, `components/fury` | A-04 | port | profile key provider (conflicts 31, 32): key travels with the profile |
| [0120-performance-memory](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0120-performance-memory.patch) | +15 / −0 | `third_party/blink` | 3 | port | `performance.memory` limits |
| [0121-battery-status](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0121-battery-status.patch) | +60 / −0 | `third_party/blink` | 21 | port |  |
| [0122-network-information](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0122-network-information.patch) | +81 / −0 | `third_party/blink` | 19 | port |  |
| [0123-built-in-ai](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0123-built-in-ai.patch) | +32 / −7 | `chrome/browser` | — | ideas | availability of Chrome's built-in AI APIs; candidate for a future register row |
| [0130-mobile-mode](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0130-mobile-mode.patch) | +233 / −0 | `chrome/browser`, `content/child`, `third_party/blink` | — | skip | mobile models are outside the product (desktop only) |
| [0131-mobile-screen](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0131-mobile-screen.patch) | +386 / −20 | `content/browser`, `third_party/blink` | — | skip |  |
| [0132-mobile-touch](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0132-mobile-touch.patch) | +473 / −3 | `components/input`, `content/browser` | — | skip |  |
| [0133-mobile-window](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0133-mobile-window.patch) | +79 / −0 | `chrome/browser` | — | skip |  |
| [0134-mobile-center](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0134-mobile-center.patch) | +20 / −0 | `chrome/browser` | — | skip |  |
| [0135-mobile-sensors](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0135-mobile-sensors.patch) | +441 / −0 | `content/browser` | — | skip |  |
| [0136-mobile-apis](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0136-mobile-apis.patch) | +26 / −1 | `extensions`, `third_party/blink` | — | skip |  |
| [0300-remove-cdc-vars](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0300-remove-cdc-vars.patch) | +19 / −0 | `third_party/blink` | 28 | port | automation leftovers |
| [0302-devtools-lock](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0302-devtools-lock.patch) | +104 / −0 | `chrome/browser`, `components/fury` | — | skip | product policy, not a surface |
| [0303-data-export-lock](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0303-data-export-lock.patch) | +52 / −0 | `chrome/browser`, `components/fury` | — | skip | product policy |
| [0305-background-window](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0305-background-window.patch) | +77 / −2 | `chrome/browser`, `components/fury` | 4 | ideas | replaced by the offscreen host (A-01) |
| [0900-branding](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0900-branding.patch) | +9 / −9 | `chrome/app` | — | skip | own branding (`95-branding`) |
| [0901-disable-google-services](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0901-disable-google-services.patch) | +28 / −1 | `components/safe_browsing` | — | reference | ungoogled-chromium covers most; check Safe Browsing default |
| [0902-no-api-keys-infobar](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0902-no-api-keys-infobar.patch) | +17 / −13 | `chrome/browser` | — | reference | UI noise without Google API keys |
| [0903-mac-quit-with-last-window](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0903-mac-quit-with-last-window.patch) | +75 / −1 | `chrome/browser` | — | skip |  |
| [0904-windows-profile-name](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0904-windows-profile-name.patch) | +59 / −0 | `chrome/browser` | — | skip | manager UI |
| [0905-profile-badge](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0905-profile-badge.patch) | +120 / −0 | `chrome/browser` | — | skip | manager UI |
| [0906-translate-without-api-key](https://github.com/furyteamtop/fury-antidetect-browser/blob/53f7807cb762ff56aa787163de7e111c5c2a2241/core/patches/0906-translate-without-api-key.patch) | +26 / −1 | `components/translate` | — | ideas | Chrome feature parity |

### Clearcote (62 patches)

| Patch | Size | Chromium areas | Row | Verdict | Notes |
|---|---|---|---|---|---|
| [000-fingerprint-switches](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/000-fingerprint-switches.patch) | +153 / −0 | `components/ungoogled`, `content/browser` | all | ideas | values on the command line are visible to any process listing; not our delivery |
| [001-farble-seed-core](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/001-farble-seed-core.patch) | +291 / −1 | `components/ungoogled` | 10, 11, 13 | ideas | seed derivation; ours is the SipHash core (`engine/src/luzarix/core`) |
| [002-persona-profile](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/002-persona-profile.patch) | +1079 / −0 | `chrome/browser`, `components/ungoogled`, `third_party/blink` | all | reference | persona schema and coherence lists vs our `lbp/1` model |
| [010-user-agent-and-webdriver](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/010-user-agent-and-webdriver.patch) | +473 / −8 | `components/embedder_support`, `content/browser`, `third_party/blink` | 1, 2, 28 | reference | Client Hints header side in `content/browser/client_hints` worth porting with Fury 0011 |
| [020-audio](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/020-audio.patch) | +61 / −6 | `third_party/blink` | 11 | reference |  |
| [030-hardware-concurrency](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/030-hardware-concurrency.patch) | +162 / −2 | `third_party/blink` | 3 | port | covers worker navigators |
| [040-fonts](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/040-fonts.patch) | +542 / −0 | `third_party/blink` | 12 | reference | 542 lines in one file |
| [050-shadow-dom](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/050-shadow-dom.patch) | +7 / −35 | `third_party/blink` | 28 | ideas |  |
| [060-canvas](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/060-canvas.patch) | +457 / −142 | `third_party/blink` | 10 | reference |  |
| [065-canvas-bridge](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/065-canvas-bridge.patch) | +1357 / −0 | `third_party/blink` | 10 | reference | large (1357 lines) |
| [070-webgl-gpu](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/070-webgl-gpu.patch) | +1164 / −44 | `third_party/blink` | 8 | reference | GPU data tables: compare with our catalogue, values not copied |
| [071-webgl2-extension-split](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/071-webgl2-extension-split.patch) | +33 / −7 | `components/ungoogled`, `third_party/blink` | 8 | reference |  |
| [075-webgpu-coherence](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/075-webgpu-coherence.patch) | +89 / −0 | `third_party/blink` | 9 | reference |  |
| [090-timezone](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/090-timezone.patch) | +37 / −2 | `third_party/blink` | 5 | reference |  |
| [092-language-locale-coherence](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/092-language-locale-coherence.patch) | +24 / −0 | `third_party/blink` | 6 | reference |  |
| [100-webrtc-leak](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/100-webrtc-leak.patch) | +93 / −1 | `third_party/blink`, `third_party/webrtc` | 18 | reference |  |
| [110-runtime-enable](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/110-runtime-enable.patch) | +5 / −2 | `v8` | 28 | ideas | CDP `Runtime.enable` leak (§10.6) |
| [120-headless](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/120-headless.patch) | +1 / −1 | `headless` | — | skip | no headless mode in our engine |
| [130-humanized-input](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/130-humanized-input.patch) | +907 / −4 | `content/browser`, `third_party/blink` | — | ideas | our input is native `lba/1` input (§8) |
| [140-screen](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/140-screen.patch) | +276 / −0 | `third_party/blink` | 4 | reference |  |
| [141-media-queries](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/141-media-queries.patch) | +130 / −9 | `third_party/blink` | 24 | port |  |
| [142-touch-pointer-coherence](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/142-touch-pointer-coherence.patch) | +13 / −2 | `components/ungoogled`, `third_party/blink` | 23 | reference |  |
| [145-storage-quota](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/145-storage-quota.patch) | +19 / −0 | `third_party/blink` | 20 | port |  |
| [146-perf-memory](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/146-perf-memory.patch) | +8 / −2 | `third_party/blink` | 3 | reference |  |
| [147-media-capabilities](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/147-media-capabilities.patch) | +89 / −3 | `third_party/blink` | 16 | port |  |
| [148-media-devices](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/148-media-devices.patch) | +27 / −2 | `content/browser` | 15 | reference |  |
| [150-device-sensors](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/150-device-sensors.patch) | +162 / −146 | `third_party/blink` | — | skip | desktop models have no sensors |
| [160-coherence-misc](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/160-coherence-misc.patch) | +119 / −4 | `chrome/renderer`, `third_party/blink` | misc | reference |  |
| [170-speech-voices](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/170-speech-voices.patch) | +349 / −3 | `components/ungoogled`, `content/browser`, `third_party/blink` | 14 | reference |  |
| [180-geolocation](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/180-geolocation.patch) | +40 / −0 | `third_party/blink` | 7 | reference |  |
| [200-agent-and-humanized-input](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/200-agent-and-humanized-input.patch) | +2691 / −1 | `chrome/app`, `chrome/browser`, `content/browser`, `content/public` | — | skip | in-browser AI agent, not ours |
| [210-tls-network-persona](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/210-tls-network-persona.patch) | +231 / −5 | `content/browser`, `net` | 29 | excluded | changes the TLS ClientHello; our rule: TLS and HTTP stay Chrome's own (row 29) |
| [220-no-farble-switch](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/220-no-farble-switch.patch) | +16 / −8 | `third_party/blink` | — | skip |  |
| [900-windows-build-fixes](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/900-windows-build-fixes.patch) | +23 / −16 | `build`, `chrome/app`, `chrome/installer`, `ui` | build | ideas | Chromium 151 build fixes; check against 158 if the build trips |
| [905-rc-invoked-guard](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/905-rc-invoked-guard.patch) | +1 / −1 | `chrome/app` | build | ideas |  |
| [955-webgl-persona-parity](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/955-webgl-persona-parity.patch) | +81 / −14 | `components/ungoogled`, `third_party/blink` | 8 | reference |  |
| [960-r13-fixes](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/960-r13-fixes.patch) | +20 / −14 | `components/ungoogled`, `third_party/blink` | misc | reference |  |
| [961-client-hint-dpr-coherence](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/961-client-hint-dpr-coherence.patch) | +71 / −15 | `components/ungoogled`, `content/browser`, `third_party/blink` | 2, 4 | reference |  |
| [962-persona-dpr-and-pointer-coherence](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/962-persona-dpr-and-pointer-coherence.patch) | +62 / −3 | `third_party/blink` | 4, 23 | reference |  |
| [963-socks5-auth](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/963-socks5-auth.patch) | +31 / −0 | `content/browser`, `net` | — | ideas | the engine talks only to our gateway; upstream proxies are the gateway's job (B3) |
| [964-portable-profile-key](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/964-portable-profile-key.patch) | +191 / −0 | `chrome/browser`, `components/ungoogled` | A-04 | reference | same goal as Fury 0110 |
| [965-ucrt-tanh-windows-persona](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/965-ucrt-tanh-windows-persona.patch) | +199 / −1 | `v8` | — | ideas | `Math.tanh` reads the host libm since Chrome 148: matters for cross-OS models (stage E) |
| [966-angle-hlsl-dialect-optin](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/966-angle-hlsl-dialect-optin.patch) | +120 / −2 | `third_party/angle` | 8 | ideas | shader compiler differences |
| [967-webgpu-clamp-persona-limits](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/967-webgpu-clamp-persona-limits.patch) | +19 / −5 | `third_party/blink` | 9 | reference |  |
| [968-webgl-precision-d3d11](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/968-webgl-precision-d3d11.patch) | +33 / −1 | `third_party/blink` | 8 | reference |  |
| [969-webgl-drop-d3d-impossible-extensions](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/969-webgl-drop-d3d-impossible-extensions.patch) | +30 / −0 | `third_party/blink` | 8 | reference |  |
| [970-webgpu-preferred-canvas-format](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/970-webgpu-preferred-canvas-format.patch) | +16 / −0 | `third_party/blink` | 9 | reference |  |
| [971-system-ui-font-windows-persona](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/971-system-ui-font-windows-persona.patch) | +18 / −0 | `third_party/blink` | 12 | reference |  |
| [972-persona-window-frame-coherence](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/972-persona-window-frame-coherence.patch) | +34 / −20 | `third_party/blink` | 4 | reference |  |
| [973-socks5-udp-associate](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/973-socks5-udp-associate.patch) | +937 / −13 | `content/browser`, `net`, `services` | — | ideas | RFC 1928 UDP ASSOCIATE reference for the gateway (B3), written in Rust |
| [974-persona-coherence-validator](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/974-persona-coherence-validator.patch) | +843 / −11 | `chrome/app`, `components/ungoogled` | — | ideas | our validator (B2) checks the model before start |
| [975-persona-window-fits-work-area](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/975-persona-window-fits-work-area.patch) | +115 / −2 | `chrome/browser` | 4 | reference |  |
| [976-android-uniform-limit-coherence](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/976-android-uniform-limit-coherence.patch) | +6 / −0 | `components/ungoogled` | — | skip |  |
| [977-persona-active-predicate](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/977-persona-active-predicate.patch) | +144 / −55 | `chrome/browser`, `components/ungoogled`, `content/browser`, `third_party/blink` | — | ideas |  |
| [978-proxy-auth-engine-side](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/978-proxy-auth-engine-side.patch) | +76 / −0 | `content/browser`, `net` | — | ideas | gateway (B3) |
| [979-battery-dispatcher-seam](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/979-battery-dispatcher-seam.patch) | +52 / −32 | `third_party/blink` | 21 | reference |  |
| [980-persona-schema-v2](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/980-persona-schema-v2.patch) | +230 / −16 | `components/ungoogled`, `content/browser` | — | ideas |  |
| [981-schema2-measured-draws](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/981-schema2-measured-draws.patch) | +58 / −9 | `components/ungoogled`, `third_party/blink` | — | ideas |  |
| [982-webgpu-features-per-model](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/982-webgpu-features-per-model.patch) | +79 / −0 | `components/ungoogled`, `third_party/blink` | 9 | reference |  |
| [983-webgpu-architecture-per-model](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/983-webgpu-architecture-per-model.patch) | +101 / −10 | `components/ungoogled` | 9 | reference |  |
| [984-socks5-auth-implementation](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/984-socks5-auth-implementation.patch) | +131 / −2 | `net` | — | ideas | gateway (B3) |
| [985-webgl-stencil-masks](https://github.com/clearcotelabs/clearcote-browser/blob/9f7a74e932309e46f38a6f421f73cc49161eb42d/patches/985-webgl-stencil-masks.patch) | +73 / −4 | `components/ungoogled`, `third_party/blink` | 8 | reference |  |

### fingerprint-chromium (18 patches)

| Patch | Size | Chromium areas | Row | Verdict | Notes |
|---|---|---|---|---|---|
| [000-add-fingerprint-switches](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/000-add-fingerprint-switches.patch) | +60 / −0 | `components/ungoogled`, `content/browser` | all | ideas | command-line delivery |
| [001-disable-runtime.enable](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/001-disable-runtime.enable.patch) | +24 / −23 | `v8` | 28 | reference | `Runtime.enable` (§10.6) |
| [002-user-agent-fingerprint](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/002-user-agent-fingerprint.patch) | +394 / −4 | `components/embedder_support`, `components/ungoogled`, `content/browser`, `third_party/blink` | 1, 2 | reference |  |
| [003-audio-fingerprint](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/003-audio-fingerprint.patch) | +49 / −1 | `third_party/blink` | 11 | reference |  |
| [005-hardware-concurrency-fingerprint](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/005-hardware-concurrency-fingerprint.patch) | +30 / −0 | `third_party/blink` | 3 | reference |  |
| [006-font-fingerprint](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/006-font-fingerprint.patch) | +188 / −0 | `third_party/blink` | 12 | reference |  |
| [007-shadow-root](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/007-shadow-root.patch) | +7 / −0 | `third_party/blink` | 28 | ideas |  |
| [009-webdriver](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/009-webdriver.patch) | +0 / −3 | `third_party/blink` | 28 | port | `navigator.webdriver` false |
| [010-headless](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/010-headless.patch) | +1 / −1 | `headless` | — | skip |  |
| [011-gpu-info](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/011-gpu-info.patch) | +2367 / −0 | `components/ungoogled`, `third_party/blink` | 8 | reference | 2 367 lines of GPU tables of unclear origin: compare, never copy values |
| [012-canvas-get-image-data](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/012-canvas-get-image-data.patch) | +288 / −123 | `third_party/blink` | 10 | reference |  |
| [013-canvas-toDataURL](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/013-canvas-toDataURL.patch) | +52 / −0 | `third_party/blink` | 10 | reference |  |
| [014-client-rects](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/014-client-rects.patch) | +95 / −10 | `third_party/blink`, `ui` | 13 | port | noise in returned rectangles only |
| [015-canvas-measure-text](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/015-canvas-measure-text.patch) | +12 / −4 | `third_party/blink` | 10 | reference |  |
| [016-webgl-readPixels](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/016-webgl-readPixels.patch) | +30 / −0 | `third_party/blink` | 8 | reference |  |
| [018-timezone](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/018-timezone.patch) | +35 / −2 | `third_party/blink` | 5 | reference |  |
| [020-webgl-getparameter-timing](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/020-webgl-getparameter-timing.patch) | +21 / −0 | `third_party/blink` | 8 | ideas | timing side channel |
| [021-device-memory-cap](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/fingerprint/021-device-memory-cap.patch) | +3 / −4 | `third_party/blink` | 3 | port |  |

### Bromite patches carried by fingerprint-chromium (2 patches)

| Patch | Size | Chromium areas | Row | Verdict | Notes |
|---|---|---|---|---|---|
| [fingerprinting-flags-client-rects-and-measuretext](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/bromite/fingerprinting-flags-client-rects-and-measuretext.patch) | +114 / −2 | `chrome/browser`, `content/browser`, `content/child`, `third_party/blink` | 10, 13 | excluded | Bromite, GPL-3.0 |
| [flag-fingerprinting-canvas-image-data-noise](https://github.com/adryfish/fingerprint-chromium/blob/13b89eae304123f0710f2d33fd0816a2f61d7ffc/patches/extra/bromite/flag-fingerprinting-canvas-image-data-noise.patch) | +183 / −1 | `chrome/browser`, `content/browser`, `content/child`, `third_party/blink` | 10 | excluded | Bromite, GPL-3.0 |


## Chosen source per surface

The «Source» column of [`../surfaces.md`](../surfaces.md) now names these. F = Fury, C = Clearcote, FC =
fingerprint-chromium; numbers are patch numbers.

| # | Surface | Base | References |
|---|---|---|---|
| 1 | `user_agent` | port F 0010 | C 010, FC 002 |
| 2 | `client_hints` | port F 0011 + header side of C 010 | C 961, FC 002 |
| 3 | `hardware` | port F 0012, F 0120, C 030 (workers), FC 021 | C 146, FC 005 |
| 4 | `screen` | own (offscreen host, A-01) | F 0020, C 140, 972, 975, 961, 962 |
| 5 | `timezone` | native mechanism | F 0080, C 090, FC 018 |
| 6 | `locale` | native mechanism | F 0081, C 092 |
| 7 | `geolocation` | port F 0082 | C 180 |
| 8 | `webgl` | port F 0031, values from our catalogue | C 070, 071, 955, 968, 969, 985; FC 011, 016; ideas C 966, FC 020 |
| 9 | `webgpu` | port F 0032 | C 075, 967, 970, 982, 983 |
| 10 | `canvas` | port F 0030; idea of Brave | C 060, 065; FC 012, 013, 015 |
| 11 | `audio` | port F 0040 | C 020, FC 003 |
| 12 | `fonts` | port F 0050, 0051, 0052 | C 040, 971; FC 006 |
| 13 | `client_rects` | port FC 014 | F 0033 |
| 14 | `voices` | port F 0041 | F 0042, C 170 |
| 15 | `media_devices` | port F 0060 | C 148 |
| 16 | `media_capabilities` | port C 147 + own | — |
| 17 | `eme` | known gap | ideas F 0063–0065 |
| 18 | `webrtc` | own (UDP relay, §6.3) + port F 0070 | C 100; fallback idea F 0071 |
| 19 | `network_information` | port F 0122 | — |
| 20 | `storage_quota` | port C 145 | — |
| 21 | `battery` | port F 0121 | C 979 |
| 22 | `keyboard` | own | — |
| 23 | `touch` | own | C 142, 962 |
| 24 | `media_queries` | port C 141 + own | — |
| 25 | `native_theme` | port F 0021 + own | — |
| 26 | `permissions` | native; port F 0090 for consistency | — |
| 27 | `plugins` | native | — |
| 28 | `automation_signals` | port F 0300, FC 009; ideas of rebrowser | C 110, FC 001 (`Runtime.enable`) |
| 29 | `tls` | native | C 210 excluded |
| 30 | `clipboard` | own | — |
| 31 | `timers` | native | — |

Outside the register: per-profile encryption key — port F 0110, reference C 964 (WU-A-04).

## Next

- B2 work units port per surface with attribution: `NOTICE` lists Fury (BSD-3, «The Fury Authors»), Clearcote
  (BSD-3, «Clearcote Labs and the Clearcote contributors») and fingerprint-chromium (BSD-3) when the first ported
  patch lands; each patch header names its origin file and commit above.
- A-06 decides the delivery path the ported reading points use.
