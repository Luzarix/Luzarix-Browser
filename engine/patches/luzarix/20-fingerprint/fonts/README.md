# 20-fingerprint/fonts

Fonts (row 12): a page finds only the fonts of its device model, by every route — CSS matching, `document.fonts.check`,
`local()`, `queryLocalFonts()`. The filter lives in the browser, where Windows renderers get their fonts, and is bound
per renderer process (one browser context each), so a renderer cannot go around it. See `../README.md` for the rules
of the hooks.

A font file is on the model's device when one of its faces' names is in the model's list (`core::FontNameSet`), so a
family is either everywhere or nowhere; a hidden family answers as a family the host does not have, a hidden fallback
font as no font for that character, and Blink goes on to the next installed font. Blink's last-resort families are never
hidden. The rules (narrowing only, the last resort exempt, `queryLocalFonts()` agreeing with what renders) follow Fury
0050–0052 (BSD-3, `NOTICE`); the filter point is the one A-06 fixed, moved to the FontDataService Chromium 159 uses.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `font-filter.patch` | `RenderProcessHostImpl::IOThreadHostImpl::BindHostReceiver()` (FontDataService: family lookup, the font for a character, the family list, the default typeface); `RenderProcessHostImpl::RegisterMojoInterfaces()` (the DirectWrite font proxy, which answers `local()`); `FontAccessManager::EnumerateLocalFonts()` (`queryLocalFonts()`) | `luzarix::hooks::BindModelFontData(process)`, `ModelFontProxyBinder(process, chrome)`, `ModelLocalFonts(process, callback)`; the process's fonts are set by `model::DeliverToRenderer()` (`hooks::SetProcessFonts`) | 12 |

The user's own fonts arrive in the model's list; fonts the user imported into the profile's data folder are not loaded
by the engine yet (no `lbc/1` field names that folder).
