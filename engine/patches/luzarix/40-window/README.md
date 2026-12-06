# 40-window

Offscreen windows (`--luzarix-window=offscreen`): the browser's own window code with no desktop window. The windows
are created like headless Chrome's on Windows (a cloaked HWND that is never shown, `HWNDMessageHandlerHeadless`), but
nothing else of headless mode is switched on: no `HeadlessChrome` user agent, no mock input method, no headless
behaviour in `chrome/`.

| Patch | Hook | Calls |
|---|---|---|
| `offscreen-window-host.patch` | `views::CreateDesktopScreen()` | `luzarix::window::IsOffscreen()`: the screens of the model (`DesktopScreenWinHeadless`) instead of the host monitors |
| | `aura::WindowTreeHost` constructor | native occlusion tracking off for offscreen windows |
| | `views::DesktopWindowTreeHostWin::Init()` / destruction | compositor with external BeginFrame control; `luzarix::window::OffscreenBeginFrames` issues frames at the model's refresh rate |
