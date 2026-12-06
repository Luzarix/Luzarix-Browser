# A-01 — Offscreen window host on Windows

| | |
|---|---|
| Question | Can a profile run with the browser's own window code and no desktop window, so that a page cannot tell it from a visible window (visibility, focus, frame rate, sizes, screen), and do popups render offscreen? Variant (a) own window host, or (b) OSR at `RenderWidgetHostView` level? |
| Method | Hooks in the local engine build (Chromium 158.0.8127.107, owner's PC: i5-9400F, GTX 1660, 1920×1080 at 144 Hz, DPR 1). Every signal is read by a page served from memory, without CDP. Parity: the collector of `lb-parity` runs once in a `visible` window on a hidden desktop (never the user's screen) and once `offscreen` with the screen and refresh rate the visible run saw; `lb-parity diff` compares (`engine/build/parity.py`). Popups: native input of the engine's development driver, pictures of the browser's own windows and surfaces (`engine/build/offscreen_popups.py`). |
| Date | 2026-12-06 |
| Verdict | **go — variant (a)**. Parity 0 differences of 88 signals (twice), no window on the desktop, BeginFrames at the model's refresh rate, `<select>`, date picker, context menu and JS alert render offscreen. ADR [0002](../adr/0002-offscreen-window-host.md). |

## The host: variant (a), built on Chromium's headless window classes

Chromium 158 already has, for its new headless mode on Windows, everything a window host without a desktop window
needs, below `chrome/`:

- `views::DesktopScreenWinHeadless` — screens from a description (`--screen-info`) instead of the monitors;
- `views::HWNDMessageHandlerHeadless` — chosen for every window when the screen is headless: the HWND exists but is
  cloaked for DWM and never shown; bounds, show state, activation and focus are kept virtually, so the upper layers
  see an ordinary shown, active window.

Headless mode itself (`--headless`) switches on much more that a page can see or that breaks parity: the
`HeadlessChrome` user agent, a mock input method (no IME), paint holding off, automation-controlled behaviour, a
software output device, and `IsHeadlessMode()` branches in `chrome/` (incognito by default, no download bubble,
prerender off …). The offscreen mode (`--luzarix-window=offscreen`) takes only the two window classes. Hooks
(`engine/patches/luzarix/40-window/`; the series footprint is 8 upstream files including build files):

| Hook | Why |
|---|---|
| `views::CreateDesktopScreen()` → headless screen when offscreen | screens from the model, not from the host monitors |
| `aura::WindowTreeHost` → native occlusion tracking off when offscreen | a cloaked window counts as occluded: the page would turn `hidden` |
| `views::DesktopWindowTreeHostWin` init / teardown → compositor with external BeginFrame control + `luzarix::window::OffscreenBeginFrames` | frames at the model's refresh rate (below) |

`engine/patches/luzarix/00-component/` connects the component to the browser (`luzarix::OnBrowserStarted()` from
`ChromeBrowserMainParts::PostBrowserStart()`); `//luzarix` is part of the `chrome` target from this spike on.

Variant (b) is not needed: the real browser window, its frame, tabs, dialogs and popups all run unchanged.

## The frame clock

Without a shown window the host monitor's vsync still drives a window (measured: 144 Hz offscreen on the 144 Hz
monitor before the clock existed). Offscreen windows now create their compositor with external BeginFrame control;
`OffscreenBeginFrames` issues BeginFrames from `FrameClock` (ticks at `timebase + n × interval`, precise delayed
tasks) only while viz asks for them. viz accepts one BeginFrame at a time and answers once the display has drawn —
often right at the next tick: the first version dropped every second tick (**30.0 Hz** for a 60 Hz model). A tick
that comes while the previous frame is unanswered now waits and is issued with its own time as soon as the answer
arrives within that tick's interval; later, it is dropped as a display skips a vsync.

| Model refresh rate (host 144 Hz) | 240 `requestAnimationFrame` intervals | Rate |
|---|---|---|
| 60 Hz | 3999.8 ms, median 16.7 ms | **60.0 Hz** |
| 144 Hz (parity run) | 1666.6 ms (visible window: 1666.5 ms) | **144.0 Hz** (visible 144.0) |
| 60 Hz, DPR 1.5 model | 3999.9 ms | 60.0 Hz |

The model's rate may not exceed the host display's: presentation still waits for the real vsync.

## Results

| Done-when | Result |
|---|---|
| A profile runs with no desktop window | every run: 0 top-level windows of the engine shown on the caller's desktop (all cloaked) |
| `visibilityState = visible`, focus | `visible`, `document.hasFocus() = true` (the headless handler activates the window virtually) |
| rAF at the model's refresh rate | 60.0 Hz on a 144 Hz host; 144.0 Hz when the model claims 144 (table above) |
| Outer size = model window with frame | `outerWidth/Height` 1280×800 = the window, `inner` 1264×705 (frame, tab strip and toolbar of the real browser), `screenX/Y` 120, 80 — equal to the visible window |
| Screen from the model | `--screen-info` (Chromium's syntax) until the control channel delivers the model: 1920×1080 / avail 1032 as the host; a 2560×1440 DPR 1.5 model gives `screen` 1707×960, avail 912, `devicePixelRatio` 1.5 |
| `<select>`, date picker, context menu, JS alert render offscreen | all four, opened by native input (trusted `mousedown`/`mouseup`/`click`/`contextmenu`, `detail` 1); pictures below |
| Parity tool shows 0 differences against `visible` | **passed: 88 signals compared, 0 differences** ([A-01-parity.md](A-01-parity.md)), repeated in a second run |

Signals compared (`lb-parity` collector): `navigator.*`, `userAgentData` with high-entropy values, `screen.*`,
window sizes and position, DPR, 15 media queries, focus and visibility, frame rate, timer drift, 10 permissions,
WebGL (vendor, renderer, version, limits, extensions) and WebGPU, 7 codecs, 20 font probes, canvas and audio
hashes. The user agent stays Chrome's (`Chrome/158.0.0.0`), `navigator.webdriver` is false, WebGL reports the real
GPU through ANGLE D3D11.

Popups (pictures of the browser's own windows and surfaces, kept with the run outputs):

| Popup | Where it lives offscreen |
|---|---|
| JS `alert()` | `JavaScriptTabModalDialogViewViews`, a child of the browser window: in the window's own picture |
| Context menu | a separate cloaked window (Views menu, 369×405, dark theme) |
| `<select>` | a separate cloaked window holding the renderer's popup surface (200×98, right below the control) |
| Date picker (`showPicker()`) | a separate cloaked window with the renderer's page popup (218×281 calendar) |

Two picture paths had to change: `ui::GrabWindowSnapshot` on Windows uses `PrintWindow`, which gives nothing for a
cloaked window — pictures come from the compositor (`GrabWindowSnapshotAura`) or from the view's surface
(`CopyFromSurface`); the host window of a renderer popup gives no picture of its own, its surface does. Capture must
work the same way (A-02).

## Findings for the production work units

1. **Popups are separate windows** (menus, `<select>`, pickers) with their own compositors. Capture (A-02, B4-04)
   composes them over the page frame by their screen bounds, or offscreen mode parents menus inside the browser
   window (`DesktopNativeWidgetTopLevelHandler` for `WINDOW_TYPE_MENU`, Chrome's widget type choice) so one
   compositor holds everything (B4-02). The host bounds of popup windows are not reliable offscreen (a context menu
   host reported `-504, -425`, a `<select>` host `0, 0`, while the popup surface itself sits at the right place):
   B4-02 takes positions from the popup views.
2. **Native Windows dialogs** (file chooser `IFileOpenDialog`, print, colour where native) would appear on the
   desktop: offscreen mode answers them through the API (B4-02); the checks avoid them.
3. **One screen per browser process.** `display::Screen` is process-wide; pooled hosts need the screen a page sees
   to come from its `BrowserContext` (B4-01 with A-04's process model).
4. **Frame insets at other DPRs** follow Chrome's own Windows frame code; whether they equal real Chrome on such a
   display is checked with the collector's catalogue of real devices (B2-08 / B4-01), not on this 100 % host.
5. **IME** keeps the real TSF input method (headless's mock method is not taken); IME composition offscreen is A-03.
6. **The hidden-desktop visible run** is a usable reference for parity without touching the user's screen (a window
   on `WinSta0\luzarix-parity` got focus and 144 Hz like on the input desktop).

## Files

- Engine: `engine/src/luzarix/browser/window/` (`window_mode`, `frame_clock`, `offscreen_begin_frames`),
  `engine/src/luzarix/browser/startup.*`, `engine/src/luzarix/browser/dev/` (development driver: steps, native
  input, pictures; inert in official builds), patches `00-component`, `40-window`.
- Checks: `engine/build/engine_session.py` (pages from memory, hidden desktop, windows of a run),
  `engine/build/parity.py`, `engine/build/offscreen_popups.py`; `lb-parity` collector's frame rate now the median
  interval after a warm-up (the first-second count differed by startup noise: 85 vs 74 frames at 144 Hz).
