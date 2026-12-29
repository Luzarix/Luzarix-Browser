# 20-fingerprint/screen

Screen, window, input class and media features (rows 4, 23, 24); the offscreen host's screens themselves come from
`../../40-window/` and `//luzarix/browser/window` (`ApplyModelScreens`: every model screen, the built-in one marked
internal). Native theme (row 25) needs no hook while the model's OS is the host's. See `../README.md` for the rules of
the hooks.

| Patch | Hook | Calls | Row |
|---|---|---|---|
| `web-preferences.patch` | content `WebContentsImpl::SetWebPreferences()`: every page's preferences, after Chrome computed its own from the host (also after a navigation), before they reach the renderer and the `Sec-CH-Prefers-*` headers | `luzarix::hooks::ApplyModelWebPreferences(context, prefs)`: `navigator.maxTouchPoints`, `pointer` / `hover` (`core::InputClassOf`), `prefers-color-scheme`, `prefers-contrast`, `prefers-reduced-motion`, `forced-colors`, `inverted-colors` of the model; `prefers-reduced-transparency` Chrome's default. Written from `engine/patches/specs/web_preferences.py` | 23, 24 |
| `screen-colors.patch` | Blink `MediaValues::CalculateColorGamut()` (DevTools emulation still first), `CalculateDeviceSupportsHDR()`, `CalculateColorBitsPerComponent()` | `luzarix::fingerprint::ScreenColorGamut()`, `ScreenHighDynamicRange()`, `ScreenBitsPerComponent()`: `color-gamut`, `dynamic-range`, `color` of the model's primary screen (reading points of Clearcote 141). Written from `engine/patches/specs/screen_colors.py` | 24 |
| `model-window.patch` | `WindowSizer::DetermineWindowBoundsAndShowState()` (a window without given bounds and with none before it), `GetDefaultWindowBounds()` | `luzarix::hooks::ModelWindowFor(profile)`: the first window of a profile has the outer bounds and the maximised state of the model's window (`outerWidth` / `outerHeight`, `screenX` / `screenY`). Later windows and popups are Chrome's own placement, beside the window before them; the size of a restored window follows from the model's screen. Written from `engine/patches/specs/model_window.py` | 4 |
