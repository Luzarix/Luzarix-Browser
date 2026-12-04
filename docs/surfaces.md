# Fingerprint surface register

Every surface a site can read, what the engine reports, where in the engine it is produced, what it must agree with,
where the base of the patch comes from and how it is tested. Values always come from the profile's device model
([`profile.md`](profile.md)); no value can be set around the model. The names in the first column are the values
of `diagnostics.disabled_surfaces`.

Tests run every surface in every context: the main frame, same-origin and cross-origin iframes, dedicated, shared
and service workers, worklets (`engine/tests/surfaces/<surface>/`, runner `WU-B2-15`).

"Native" means the surface is Chrome's own behaviour and is only verified, not changed. Engine places are guides:
Chromium's internals move, each work unit checks them against the pinned version.

| # | Surface (`name`) | What the engine reports | Engine place (guide) | Consistent with | Source | Owner | Test |
|---|---|---|---|---|---|---|---|
| 1 | `user_agent` | `navigator.userAgent`, `appVersion`, `platform`, `vendor`, the `User-Agent` header (reduced format) | user agent of the `BrowserContext`; `NavigatorID` | OS, engine version | Fury, Clearcote | WU-B2-07 | `engine/tests/surfaces/user_agent/` |
| 2 | `client_hints` | `Sec-CH-UA*`, `navigator.userAgentData`: platform and version, architecture, bitness, model, full version list, WoW64, form factors | `UserAgentMetadata` of the `BrowserContext`, network headers | OS (Windows 10 / 11 version table) | Fury, Clearcote, fingerprint-chromium | WU-B2-07 | `engine/tests/surfaces/client_hints/` |
| 3 | `hardware` | `hardwareConcurrency`, `deviceMemory` (and header), `performance.memory` limits | `NavigatorConcurrentHardware`, `NavigatorDeviceMemory`, worker navigators | device class, architecture | fingerprint-chromium | WU-B2-07 | `engine/tests/surfaces/hardware/` |
| 4 | `screen` | `screen.*`, `availTop/Left`, `devicePixelRatio`, `outerWidth/Height`, `screenX/Y`, `screen.isExtended`, Window Management API, CSS `resolution` / `device-width` | `display::Screen` of the offscreen window; `ScreenInfo` override in visible mode | window inside the available area; window frame of the OS | own | WU-B2-08 | `engine/tests/surfaces/screen/` |
| 5 | `timezone` | `Date`, `Intl`, `getTimezoneOffset` | renderer `TimeZoneController` at start | proxy geo, language | native mechanism | WU-B2-09 | `engine/tests/surfaces/timezone/` |
| 6 | `locale` | `navigator.language(s)`, `Accept-Language`, default `Intl` locale, number and date formats | `LocaleController`; `accept_language` of the `NetworkContext` | geo | native mechanism | WU-B2-09 | `engine/tests/surfaces/locale/` |
| 7 | `geolocation` | coordinates and accuracy | geolocation provider in the browser process | time zone | own | WU-B2-09 | `engine/tests/surfaces/geolocation/` |
| 8 | `webgl` | vendor / renderer (`UNMASKED_*`), every `getParameter`, extensions, `getShaderPrecisionFormat`, context attributes; `readPixels` noise | `WebGLRenderingContextBase` | OS ↔ ANGLE string format (`D3D11` on Windows, `ANGLE Metal Renderer: Apple M…` on macOS); WebGPU | Fury, Clearcote, fingerprint-chromium | WU-B2-10 | `engine/tests/surfaces/webgl/` |
| 9 | `webgpu` | `GPUAdapterInfo` (vendor, architecture, device, description), features, limits | `GPUAdapter` | the same GPU set as WebGL | own | WU-B2-10 | `engine/tests/surfaces/webgpu/` |
| 10 | `canvas` | deterministic noise on readback: `getImageData`, `toDataURL`, `toBlob`, `convertToBlob` | canvas readback paths | the same in workers | idea of Brave, Fury | WU-B2-11 | `engine/tests/surfaces/canvas/` |
| 11 | `audio` | noise of `OfflineAudioContext` results and `AnalyserNode` data; `sampleRate`, `baseLatency`, `outputLatency`, `maxChannelCount` | `AudioBuffer`, `AnalyserNode`, `AudioContext` | OS, output device | fingerprint-chromium, Fury | WU-B2-11 | `engine/tests/surfaces/audio/` |
| 12 | `fonts` | availability (CSS matching, `document.fonts.check`, `local()`), `queryLocalFonts()` list | font matching in the renderer and the browser's font proxy (point fixed in WU-A-06) | OS, language | Clearcote, fingerprint-chromium | WU-B2-12 | `engine/tests/surfaces/fonts/` |
| 13 | `client_rects` | small deterministic noise in the rectangles returned (never in layout); off by default | `Element::getBoundingClientRect`, `Range` | — | fingerprint-chromium | WU-B2-11 | `engine/tests/surfaces/client_rects/` |
| 14 | `voices` | `speechSynthesis.getVoices()`; `speak()` uses a real host voice | `SpeechSynthesis` | OS, language | idea of Fury | WU-B2-12 | `engine/tests/surfaces/voices/` |
| 15 | `media_devices` | `enumerateDevices`: kinds, counts, labels after permission; ids salted per profile and origin | `MediaDevicesDispatcherHost` | — | own | WU-B2-13 | `engine/tests/surfaces/media_devices/` |
| 16 | `media_capabilities` | `canPlayType`, `MediaSource.isTypeSupported`, `MediaCapabilities` (smooth, power efficient), `RTCRtp*.getCapabilities` | media, WebRTC | OS and GPU class | own | WU-B2-13 | `engine/tests/surfaces/media_capabilities/` |
| 17 | `eme` | `requestMediaKeySystemAccess` | — | as Chrome on that OS | known gap | WU-B2-13 | `engine/tests/surfaces/eme/` |
| 18 | `webrtc` | ICE candidates and addresses by the network mode ([`network.md`](network.md)) | `P2PSocketManager`, IP policy | the proxy's exit IP | own, idea of Fury | WU-B3-08 | `tests/leaks/webrtc/` (WU-B3-09) |
| 19 | `network_information` | `navigator.connection`: `effectiveType`, `rtt`, `downlink`, `saveData` (rounded as Chrome) | renderer `NetworkStateNotifier` | proxy latency | own | WU-B2-09 | `engine/tests/surfaces/network_information/` |
| 20 | `storage_quota` | `navigator.storage.estimate()` quota | the profile's `QuotaManager` | disk size of the model | own | WU-B2-14 | `engine/tests/surfaces/storage_quota/` |
| 21 | `battery` | `getBattery()` | `BatteryManager` | laptop / desktop | own | WU-B2-14 | `engine/tests/surfaces/battery/` |
| 22 | `keyboard` | `navigator.keyboard.getLayoutMap()`; `code` / `key` of input | `KeyboardLayoutMap`, the input path | language | own | WU-B2-09 | `engine/tests/surfaces/keyboard/` |
| 23 | `touch` | `maxTouchPoints`, `pointer` / `hover` media, touch events present | `NavigatorEvents`, media queries | OS, device class | own | WU-B2-08 | `engine/tests/surfaces/touch/` |
| 24 | `media_queries` | `prefers-color-scheme`, `prefers-reduced-motion`, `prefers-contrast`, `forced-colors`, `color-gamut` (macOS → p3), `dynamic-range`, `inverted-colors` | `MediaValues`, profile settings | OS, screen | own | WU-B2-08 | `engine/tests/surfaces/media_queries/` |
| 25 | `native_theme` | scrollbar width and look (overlay on macOS), native form controls | `ui::NativeTheme` per profile | OS | own | WU-B2-08 | `engine/tests/surfaces/native_theme/` |
| 26 | `permissions` | default states as in Chrome | native | — | native | WU-B2-14 | `engine/tests/surfaces/permissions/` |
| 27 | `plugins` | Chrome's standard list with the built-in PDF viewer | native (checked unchanged by ungoogled-chromium) | — | native | WU-B2-14 | `engine/tests/surfaces/plugins/` |
| 28 | `automation_signals` | `navigator.webdriver = false` always; no automation flags or banners; `window.chrome` as in Chrome | `90-automation` patches | — | ideas of rebrowser | WU-B2-14 | `engine/tests/surfaces/automation_signals/` |
| 29 | `tls` | not changed: BoringSSL and the network stack equal Chrome of the same version | compared with real Chrome (JA4, HTTP/2) | version | native | WU-B9-05 | TLS / HTTP2 comparison (WU-B9-05) |
| 30 | `clipboard` | the profile's own clipboard offscreen; the system one only in visible mode by choice | `ui::Clipboard` per profile | — | own | WU-B4-06 | `engine/tests/surfaces/clipboard/` |
| 31 | `timers` | `performance.now`, timers as in Chrome | native | — | native | WU-B2-15 | `engine/tests/surfaces/timers/` |
