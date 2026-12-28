# 90-automation

No automation trace reaches a page (row 28 of `docs/reference/surfaces.md`, `automation_signals`): what a driven Chrome shows
and a Chrome nobody drives does not. The service starts the engine without automation switches; these hooks keep the
values right whatever switch or DevTools override is used. See `../20-fingerprint/README.md` for the rules of the
hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `navigator-webdriver.patch` | Blink `Navigator::webdriver()` | `luzarix::fingerprint::HidesAutomation()`: `navigator.webdriver` stays false in a profile with a model (`--enable-automation`, `--remote-debugging-pipe` or `Emulation.setAutomationOverride` would turn it on); the behaviour of fingerprint-chromium 009 and Fury 0300. Written from `engine/patches/specs/navigator_webdriver.py` | 28 |
| `inspector-reads.patch` | V8's inspector: `value-mirror.cc` (errors, previews, array-likes), `injected-script.cc` (`console.table` columns); `debug-interface` `PeekProperty()`, `ErrorUtils::PeekStack()` | — (V8 cannot call the component): what a page logs is described for a DevTools client without running the page's code. In Chrome a listening client makes V8 call `Error.prepareStackTrace` and getters planted on errors, lists and logged objects, which tells the page that DevTools are connected. Written from `engine/patches/specs/inspector_reads.py` | 28 |
