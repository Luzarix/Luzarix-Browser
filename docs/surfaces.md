# Fingerprint surface register

Every surface a site can read, what the engine reports, where in the engine it is produced, what it must agree with,
where the base of the patch comes from and how it is tested. Values always come from the profile's device model
([`profile.md`](profile.md)); no value can be set around the model. The names in the first column are the values
of `diagnostics.disabled_surfaces`.

Tests run every surface in every context: the main frame, same-origin and cross-origin iframes, dedicated, shared
and service workers, worklets (`engine/tests/surfaces/<surface>/`, runner `WU-B2-15`). Until the runner exists,
`engine/build/surfaces_check.py` runs the pages of rows 1–6, 8, 10, 19–28, 32 and 34 against device models
([`reports/A-06-surfaces.md`](reports/A-06-surfaces.md)). The model reaches the engine as ADR 0007 describes.

Native signals count as much as API values (owner, 2026-12-04): a page can measure the real CPU and GPU through
WebAssembly, math precision, rendering and compute output and timing. Hence the claimed hardware never exceeds the
real one and stays in its family (rows 32–35), and every reported limit is also enforced. "Native" means the
surface is Chrome's own behaviour and is only verified, not changed. Sources (chosen in
[`reports/A-07-patch-inventory.md`](reports/A-07-patch-inventory.md)): F = Fury, C = Clearcote, FC =
fingerprint-chromium, followed by patch numbers; the first one named is ported (logic kept, values from the
model), "ref." ones are compared only. Engine places are guides:
Chromium's internals move, each work unit checks them against the pinned version.

| # | Surface (`name`) | What the engine reports | Engine place (guide) | Consistent with | Source | Owner | Test |
|---|---|---|---|---|---|---|---|
| 1 | `user_agent` | `navigator.userAgent`, `appVersion`, `platform`, `vendor`, the `User-Agent` header (reduced format) | user agent of the `BrowserContext`; `NavigatorID` | OS, engine version | F 0010; ref. C 010, FC 002 | WU-B2-07 | `engine/tests/surfaces/user_agent/` |
| 2 | `client_hints` | `Sec-CH-UA*`, `navigator.userAgentData`: platform and version, architecture, bitness, model, full version list, WoW64, form factors | `UserAgentMetadata` of the `BrowserContext`, network headers | OS (Windows 10 / 11 version table) | F 0011 + C 010 (headers); ref. C 961, FC 002 | WU-B2-07 | `engine/tests/surfaces/client_hints/` |
| 3 | `hardware` | `hardwareConcurrency`, `deviceMemory` (and header), `performance.memory` limits; behaviour: the JavaScript heap limit and worker scaling | `NavigatorConcurrentHardware`, `NavigatorDeviceMemory`, worker navigators, content's `Device-Memory` hints, the V8 heap limit of every isolate (lowered, never raised), renderer processes on the claimed number of logical processors | device class, architecture | F 0012, F 0120, C 030, FC 021 | WU-B2-07 | `engine/tests/surfaces/hardware/` |
| 4 | `screen` | `screen.*`, `availTop/Left`, `devicePixelRatio`, `outerWidth/Height`, `screenX/Y`, `screen.isExtended`, Window Management API, CSS `resolution` / `device-width` | `display::Screen` of the offscreen window (every model screen; the built-in one internal); the window sizer for a new window; `ScreenInfo` override in visible mode (open) | window inside the available area; window frame of the OS | own; ref. F 0020, C 140 / 972 / 975 | WU-B2-08 | `engine/tests/surfaces/screen/` |
| 5 | `timezone` | `Date`, `Intl`, `getTimezoneOffset` | renderer `TimeZoneController` at start | proxy geo, language | native mechanism; ref. F 0080, C 090, FC 018 | WU-B2-09 | `engine/tests/surfaces/timezone/` |
| 6 | `locale` | `navigator.language(s)`, `Accept-Language`, default `Intl` locale, number and date formats | `LocaleController`; `accept_language` of the `NetworkContext` | geo | native mechanism; ref. F 0081, C 092 | WU-B2-09 | `engine/tests/surfaces/locale/` |
| 7 | `geolocation` | coordinates and accuracy | geolocation provider in the browser process | time zone | F 0082; ref. C 180 | WU-B2-09 | `engine/tests/surfaces/geolocation/` |
| 8 | `webgl` | vendor / renderer (`UNMASKED_*`), every `getParameter`, extensions, `getShaderPrecisionFormat`, context attributes; `readPixels` noise | `WebGLRenderingContextBase` | OS ↔ ANGLE string format (`D3D11` on Windows, `ANGLE Metal Renderer: Apple M…` on macOS); WebGPU | F 0031 + own catalogue; ref. C 070 / 955 / 968 / 969, FC 011 | WU-B2-10 | `engine/tests/surfaces/webgl/` |
| 9 | `webgpu` | `GPUAdapterInfo` (vendor, architecture, device, description), features, limits | `GPUAdapter` | the same GPU set as WebGL | F 0032; ref. C 075 / 967 / 982 / 983 | WU-B2-10 | `engine/tests/surfaces/webgpu/` |
| 10 | `canvas` | deterministic noise on readback: `getImageData`, `toDataURL`, `toBlob`, `convertToBlob` | canvas readback paths | the same in workers | F 0030, idea of Brave; ref. C 060 / 065, FC 012 / 013 | WU-B2-11 | `engine/tests/surfaces/canvas/` |
| 11 | `audio` | noise of `OfflineAudioContext` results and `AnalyserNode` data; `sampleRate`, `baseLatency`, `outputLatency`, `maxChannelCount` | `AudioBuffer`, `AnalyserNode`, `AudioContext` | OS, output device | F 0040; ref. C 020, FC 003 | WU-B2-11 | `engine/tests/surfaces/audio/` |
| 12 | `fonts` | availability (CSS matching, `document.fonts.check`, `local()`), `queryLocalFonts()` list | Windows: the browser's `DWriteFontProxyImpl`, bound per renderer process (family lookup and enumeration, `MapCharacters` fallback, `MatchUniqueFont` for `local()`), and `FontAccessManager` for `queryLocalFonts()` — point fixed in WU-A-06 | OS, language | F 0050–0052; ref. C 040 / 971, FC 006 | WU-B2-12 | `engine/tests/surfaces/fonts/` |
| 13 | `client_rects` | small deterministic noise in the rectangles returned (never in layout); off by default | `Element::getBoundingClientRect`, `Range` | — | FC 014; ref. F 0033 | WU-B2-11 | `engine/tests/surfaces/client_rects/` |
| 14 | `voices` | `speechSynthesis.getVoices()`; `speak()` uses a real host voice | `SpeechSynthesis` | OS, language | F 0041; ref. F 0042, C 170 | WU-B2-12 | `engine/tests/surfaces/voices/` |
| 15 | `media_devices` | `enumerateDevices`: kinds, counts, labels after permission; ids salted per profile and origin | `MediaDevicesDispatcherHost` | — | F 0060; ref. C 148 | WU-B2-13 | `engine/tests/surfaces/media_devices/` |
| 16 | `media_capabilities` | `canPlayType`, `MediaSource.isTypeSupported`, `MediaCapabilities` (smooth, power efficient), `RTCRtp*.getCapabilities` | media, WebRTC | OS and GPU class | C 147 + own | WU-B2-13 | `engine/tests/surfaces/media_capabilities/` |
| 17 | `eme` | `requestMediaKeySystemAccess` | — | as Chrome on that OS | known gap; ideas F 0063–0065 | WU-B2-13 | `engine/tests/surfaces/eme/` |
| 18 | `webrtc` | ICE candidates and addresses by the network mode ([`network.md`](network.md)) | `P2PSocketManager`, IP policy | the proxy's exit IP | own + F 0070; ref. C 100; fallback idea F 0071 | WU-B3-08 | `tests/leaks/webrtc/` (WU-B3-09) |
| 19 | `network_information` | `navigator.connection`: `effectiveType`, `rtt`, `downlink`, `saveData` (rounded as Chrome) | renderer `NetworkStateNotifier` — native: Chrome's estimator measures the real latency through the gateway and the proxy, Chrome rounds and salts it per host (the model has no network values for F 0122's override) | proxy latency | native; ref. F 0122 | WU-B2-09 | `engine/tests/surfaces/network_information/` |
| 20 | `storage_quota` | `navigator.storage.estimate()` quota | the profile's `QuotaManager` | disk size of the model | C 145 | WU-B2-14 | `engine/tests/surfaces/storage_quota/` |
| 21 | `battery` | `getBattery()` | `BatteryManager` | laptop / desktop | F 0121; ref. C 979 | WU-B2-14 | `engine/tests/surfaces/battery/` |
| 22 | `keyboard` | `navigator.keyboard.getLayoutMap()`; `code` / `key` of input | `KeyboardLayoutMap`, the input path | language | own | WU-B2-09 | `engine/tests/surfaces/keyboard/` |
| 23 | `touch` | `maxTouchPoints`, `pointer` / `hover` media, touch events present | the page's web preferences (`WebContentsImpl::SetWebPreferences`) | OS, device class | own; ref. C 142 / 962 | WU-B2-08 | `engine/tests/surfaces/touch/` |
| 24 | `media_queries` | `prefers-color-scheme`, `prefers-reduced-motion`, `prefers-contrast`, `forced-colors`, `color-gamut` (macOS → p3), `dynamic-range`, `inverted-colors` | the page's web preferences (theme); `MediaValues` (gamut, dynamic range of the model's screen); `inverted-colors` and `video-dynamic-range` are not exposed by stable Chrome | OS, screen | C 141 + own | WU-B2-08 | `engine/tests/surfaces/media_queries/` |
| 25 | `native_theme` | scrollbar width and look (overlay on macOS), native form controls | `ui::NativeTheme` — native while the model's OS is the host's (Fluent scrollbars on every Windows); macOS overlay scrollbars with stage E | OS | F 0021 + own | WU-B2-08 | `engine/tests/surfaces/native_theme/` |
| 26 | `permissions` | default states as in Chrome | native | — | native; F 0090 | WU-B2-14 | `engine/tests/surfaces/permissions/` |
| 27 | `plugins` | Chrome's standard list with the built-in PDF viewer | native (checked unchanged by ungoogled-chromium) | — | native | WU-B2-14 | `engine/tests/surfaces/plugins/` |
| 28 | `automation_signals` | `navigator.webdriver = false` always; no automation flags or banners; `window.chrome` as in Chrome | `90-automation` patches (`Navigator::webdriver`) | — | F 0300, FC 009; ideas of rebrowser; ref. C 110, FC 001 | WU-B2-14 | `engine/tests/surfaces/automation_signals/` |
| 29 | `tls` | not changed: BoringSSL and the network stack equal Chrome of the same version | compared with real Chrome (JA4, HTTP/2) | version | native (C 210 excluded) | WU-B9-05 | TLS / HTTP2 comparison (WU-B9-05) |
| 30 | `clipboard` | the profile's own clipboard offscreen; the system one only in visible mode by choice | `ui::Clipboard` per profile | — | own | WU-B4-06 | `engine/tests/surfaces/clipboard/` |
| 31 | `timers` | `performance.now`, timers as in Chrome | native | — | native | WU-B2-15 | `engine/tests/surfaces/timers/` |
| 32 | `wasm` | WebAssembly feature set (SIMD, relaxed SIMD, threads, exceptions, memory64, …) and numeric behaviour (relaxed SIMD / FMA results differ x86 ↔ ARM), thread scaling of workers | V8 Wasm features — native, never changed | the host CPU: claimed architecture = host's, claimed cores ≤ host's (generator, validator `hardware.within_host`) | native | WU-B2-07 | `engine/tests/surfaces/wasm/` |
| 33 | `math` | bits of `Math.*` results (V8's bundled libm; `Math.tanh` uses the host libm since Chrome 148), float formatting | V8 `ieee754` — native on the model's OS | OS of the host = OS of the model; cross-OS models: idea of Clearcote 965 (stage E) | native | WU-B2-07 | `engine/tests/surfaces/math/` |
| 34 | `gpu_behaviour` | behaviour that follows the reported WebGL / WebGPU values: limits enforced (texture and buffer sizes, uniforms), hidden extensions and features really unavailable, rendering and compute output of the real GPU | WebGL validation in Blink, ANGLE caps, Dawn limits | rows 8, 9; the claimed GPU is of the host GPU's vendor (validator `hardware.within_host`) and never above its limits | own | WU-B2-10 | `engine/tests/surfaces/gpu_behaviour/` |
| 35 | `timing` | measured performance: CPU throughput and worker scaling against `hardwareConcurrency`, GPU draw and compute times against the claimed GPU class | native (the real hardware) | claimed hardware ≤ real hardware (generator, validator `hardware.within_host`) | native | WU-B2-03 | parity tool (`tests/parity/`) |
