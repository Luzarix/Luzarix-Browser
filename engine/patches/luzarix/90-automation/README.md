# 90-automation

No automation trace reaches a page (row 28 of `docs/surfaces.md`, `automation_signals`): what a driven Chrome shows
and a Chrome nobody drives does not. The service starts the engine without automation switches; these hooks keep the
values right whatever switch or DevTools override is used. See `../20-fingerprint/README.md` for the rules of the
hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `navigator-webdriver.patch` | Blink `Navigator::webdriver()` | `luzarix::fingerprint::HidesAutomation()`: `navigator.webdriver` stays false in a profile with a model (`--enable-automation`, `--remote-debugging-pipe` or `Emulation.setAutomationOverride` would turn it on); the behaviour of fingerprint-chromium 009 and Fury 0300. Written from `engine/patches/specs/navigator_webdriver.py` | 28 |
