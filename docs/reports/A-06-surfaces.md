# A-06 — Device model delivery and five surfaces end to end

| | |
|---|---|
| Question | Can the device model of a profile reach every place a page reads it — the browser context, renderer processes before the first script, every frame and worker, the network stack — without command-line values and without a JavaScript-visible trace; do five surfaces (user agent / Client Hints, hardware concurrency, time zone, WebGL strings, canvas noise) then report the model everywhere, while native signals stay consistent with it? Where is the font filter point; what is the state of DBSC in the pinned Chromium? |
| Method | Engine 158.0.8127.107 (dev build) with the delivery of ADR 0007 and the hooks of `engine/patches/luzarix/20-fingerprint/`. `engine/build/surfaces_check.py` serves the pages of `engine/tests/surfaces/` and runs the engine offscreen on fresh profiles five times: without a model, twice with model A, with model B (another seed), with model A and the six surfaces left native. Each run reports from the main frame, a same-origin iframe, a cross-site iframe (another renderer process), a dedicated, a shared and a service worker, plus request headers seen by the server. |
| Date | 2026-12-07 |
| Verdict | **go** — 345 of 345 checks pass: the model reaches every context before the first script, the five surfaces report it everywhere (headers included), no JavaScript-visible trace, native signals unchanged and consistent with the claimed hardware. Font point and DBSC decided for B2. |

## Delivery (ADR 0007)

1. **Browser process.** `//luzarix/browser/model` keeps the model per browser context. Until the engine speaks
   `lbc/1`, development builds read the `lbc/1` `model` JSON once from `LUZARIX_DEVICE_MODEL` at
   `ChromeBrowserMainParts::PreCreateThreads` (before any profile, network context or renderer) and remove the
   variable; a malformed model ends the browser. Official builds take the model only from `lbc/1` (WU-B2-06).
2. **Renderer processes.** At `RenderProcessWillLaunch` the browser sends the context's model over the
   channel-associated `luzarix.mojom.RendererModel` (as Chrome's `RendererConfiguration`): it travels on the IPC
   channel ahead of every frame and worker creation. The renderer keeps it process-wide
   (`//luzarix/renderer/fingerprint`); a renderer process serves one browser context, so this is per context.
3. **Chromium's own mechanisms where they exist.** The user agent and its metadata go through one content-level hook
   asked with the browser context (`//luzarix/browser/hooks`) into `InitializeRenderer` (frames and dedicated
   workers), shared and service worker start parameters, navigation `User-Agent`, `ClientHints` (Sec-CH-UA headers)
   and `NetworkContextParams.user_agent`. The time zone becomes the renderer's host zone in `TimeZoneController`.
   Elsewhere the C++ reading point asks the fingerprint module: `NavigatorConcurrentHardware`,
   `WebGLRenderingContextBase::getParameter`, the canvas readback paths.

The model reaches renderers without any switch on their command line; nothing runs in JavaScript.

## Results

Model A: Windows 10 build 19045, 4 cores, `America/New_York`, GPU set strings of a GeForce GTX 1650 (host: Windows
11 build 26200, i5-9400F 6 cores, `Europe/Kiev`, GTX 1660). Engine without a model = Chrome's own values (stock).
Full output: `surfaces.json` of the check (`--out`).

| Surface | Every context (main, iframe same / cross-site, dedicated, shared, service worker) | Stock |
|---|---|---|
| 1 user agent | reduced UA `Chrome/158.0.0.0`, `appVersion`, `Win32`; first script of the first page included | same string (reduced UA) |
| 2 Client Hints | brands `Chromium` / `Not.A/Brand` 24 / `Google Chrome` (Chrome's GREASE order for 158), `platformVersion` `10.0.0`, `x86`, `64`, full version list `158.0.8127.107`, `formFactors` `Desktop`, `wow64` false | no `Google Chrome` brand, `19.0.0` |
| 2 request headers | model values on every request; the same hints as stock per request: navigations and subresources `Sec-CH-UA*`, high-entropy after `Accept-CH`, cross-site frame low-entropy only, worker script fetches `User-Agent` only (as Chrome) | — |
| 3 hardware concurrency | 4 (first script included) | 6 |
| 5 time zone | `America/New_York`, offsets 300 / 240 (January / July), UTC noon = 07:00 | `Europe/Kiev` |
| 8 WebGL strings | WebGL 1 and 2: `Google Inc. (NVIDIA)`, `ANGLE (NVIDIA, NVIDIA GeForce GTX 1650 (0x00001F82) Direct3D11 vs_5_0 ps_5_0, D3D11)`; masked strings `WebKit` / `WebKit WebGL` unchanged | GTX 1660 |
| 10 canvas | 790 of 11 200 pixels moved (7.1 %), the same pixels in every context; same hash after a restart; another seed, other pixels; decoded PNG = `getImageData` | — |
| integrity | getters native (`function get hardwareConcurrency() { [native code] }` …), `getParameter`, `getImageData`, `toDataURL`, `toBlob`, `convertToBlob`, `getTimezoneOffset`, `resolvedOptions`, `getHighEntropyValues` native; `navigator` has no own properties | same |
| disabled | model A with the six surfaces in `disabled_surfaces`: every value and canvas hash equals stock | — |

**Canvas reads in Chrome itself are not exact**, and the noise adds no inexactness of its own: a region read and a
whole read of the same canvas differ in 46 half-transparent pixels by one level (unpremultiply rounding of two read
paths), and a `<canvas>` changes in 381 pixels between its first and second `getImageData` (an accelerated canvas
falls back to the CPU after a readback). With the noise: 31 and 247 such pixels, always a subset of Chrome's own —
a moved pixel reads the same on every path, because every path moves it from the same premultiplied snapshot.

**Native signals** (rows 32, 34, 35) are identical with and without the model: WebAssembly SIMD, relaxed SIMD and
threads valid; the WebGL output hash of a shaded triangle equal; WebGPU adapter `nvidia` / `turing` — the claimed
GTX 1650 is a Turing part of the same vendor, the claimed 4 cores are within the host's 6. Worker scaling (1, 2, 3, 4,
6, 8 workers; throughput in million iterations per ms): stock 2.53 / 3.80 / 6.21 / 7.51 / 7.74 / 10.4, model 2.65 /
3.81 / 6.82 / 6.50 / 8.68 / 10.0 — the same machine, as it must be; on this PC the owner's VMs held most of the CPU,
so where throughput saturates is not readable from this run.

**The development build is no timing reference**: with `dcheck_always_on` V8's unoptimised code runs about 5× slower
than Chrome for Testing 158 on this PC (10 million loop iterations in a worker: 3.8–4.4 s vs 0.64–0.80 s; optimised
main-thread code is equal, 11–15 ms both). Timing rows are measured on an official-configuration build (B2-07, B9).

Delivery cost: the changed hooks rebuilt in 11.3 min (118 ninja steps, under the VMs' load); the model costs one Mojo
message per renderer process.

## Font filter point (row 12)

On Windows a renderer never enumerates fonts itself: family lookup, family names and counts, character fallback
(`MapCharacters`) and `local()` (`MatchUniqueFont`) all go to the browser's `DWriteFontProxyImpl`
(`content/browser/renderer_host/dwrite_font_proxy_impl_win.cc`), bound **per renderer process**
(`render_process_host_impl_receiver_bindings.cc`) — so per browser context. `queryLocalFonts()` goes to the browser's
`FontAccessManager` (`FontEnumerationCache`). **Decision for WU-B2-12:** filter in the browser — bind
`DWriteFontProxyImpl` with the font list of the process's context and filter the enumeration of `FontAccessManager`
by context. One place covers CSS matching, `document.fonts.check`, fallback and `local()`, and a renderer cannot
bypass it. Fury's Blink-side filters (0050–0052) stay a reference for fallback order.

## DBSC in Chromium 158 (plan §4.6 row 3)

`net::features::kDeviceBoundSessions` is **enabled by default on Windows and macOS** in 158; the profile's network
context gets `device_bound_sessions_enabled` and a session database in the profile folder. Session keys come from
`unexportable_keys` → `crypto::GetUnexportableKeyProvider()`: the TPM on Windows (software keys only behind
`kEnableBoundSessionCredentialsSoftwareKeysForManualTesting`). TPM-wrapped keys stay on the computer: after a transfer
every bound session fails and the site sees a new device. **Decision for WU-B2-06:** a key provider of our own at
`UnexportableKeyTaskManager::GetUnexportableKeyProvider()` — software keys wrapped with the profile's data key
(`l10`), so DBSC sessions move with the profile like cookies.

## Found for stage B2

- **WU-B2-06**: `lbc/1` `contexts.open` fills the per-context model table (today every context of a host shares the
  host's model — right for `isolated`); a two-context host checks different models side by side; the DBSC key
  provider above; the development path's variable is inherited by the crash handler started before
  `PreCreateThreads` — removed with `lbc/1`.
- **WU-B2-07**: `navigator.deviceMemory` in Chrome 158 desktop is limited to [2, 32] (this PC: 32), not [0.25, 8] —
  `core::NavigatorDeviceMemory` fixed in this unit; the generator's memory statistics (Apify data of the 8 GB-cap
  era) need fresh data. The model's `deviceMemory` and its header are not hooked yet. `navigator.platform` and
  the frozen UA platform are native (same OS as the host) until stage E. Worker scaling shows the real core count
  whatever is claimed: either claim the host's cores, or bind renderer processes to as many cores as claimed (an
  idea to measure, not a decision).
- **WU-B2-10**: the service sends only the GPU set's reference until the catalogue documents reach the engine; the
  engine reads `unmasked_vendor` / `unmasked_renderer` of the record (example in `docs/examples/control-host-start.json`
  updated). WebGL `readPixels` noise follows there.
- **WU-B2-11**: Fury's tracking of exact draws (solid fills on whole pixels, unscaled raster copies — what fv.pro and
  pixelscan test) is not ported yet: a canvas of exact draws must read back unnoised.
- **WU-B2-12**: the font filter in `DWriteFontProxyImpl` and `FontAccessManager` (above).
- ungoogled-chromium's own `--fingerprinting-canvas-*` and `--fingerprinting-client-rects-noise` switches stay off:
  they add random noise that would contradict the model's.
