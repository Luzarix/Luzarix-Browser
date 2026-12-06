# 0002 — Offscreen windows: the browser's own windows, cloaked, on the model's frame clock

- Status: accepted
- Date: 2026-12-06

## Context

Profiles run by the API and Workflow Builder default to `offscreen` (plan §7.1): the real browser window code, no
window on the desktop, and a page that cannot tell the difference from `visible`. Spike A-01 had to choose between
(a) an own top-level window host without a desktop window and (b) offscreen rendering at `RenderWidgetHostView`
level as in CEF, which would need the window frame, dialogs and popups rebuilt. Chromium 158 already carries, for its
new headless mode on Windows, a screen built from a description (`DesktopScreenWinHeadless`) and a window message
handler that keeps a cloaked, never-shown HWND believed visible and active (`HWNDMessageHandlerHeadless`). Headless
mode as a whole changes what a page sees (user agent, input method, paint holding, automation behaviour, branches in
`chrome/`). Monitors also decide the BeginFrame rate: a window follows the host display's vsync.

## Decision

- Variant (a). `--luzarix-window=offscreen` (the control channel's host setting later) selects the headless *window*
  classes only: the screens come from the device model, every top-level window — browser windows, dialogs, menus,
  popups — is a cloaked HWND, and native occlusion tracking is off. Nothing else of headless mode is switched on.
- Offscreen windows draw on the model's frame clock: their compositor is created with external BeginFrame control,
  and `luzarix::window::OffscreenBeginFrames` issues BeginFrames at the model's refresh rate (stopped while viz needs
  none). One BeginFrame is in flight at a time; a late frame skips ticks, as a display keeps its vsync.
- Hooks stay three upstream functions (`views::CreateDesktopScreen`, the `aura::WindowTreeHost` constructor,
  `views::DesktopWindowTreeHostWin` init and teardown); everything else lives in `//luzarix/browser/window`.

## Consequences

- Popups and dialogs are separate cloaked windows with their own compositors: frame capture (A-02, B4-04) composes
  them over the page, or offscreen mode parents menus inside the browser window (B4-02).
- Windows' own dialogs (file chooser `IFileOpenDialog`, print) are native windows and would appear on the desktop:
  offscreen mode must answer them through the API (B4-02).
- The model's refresh rate may not exceed the host display's (presentation still waits for the real vsync); the
  generator and validator bound it like every claimed hardware value.
- Pooled hosts (several profiles per browser process) share one `display::Screen`: per-profile screens need the
  screen info a page sees to come from its `BrowserContext` (B4-01 with A-04's process model).
