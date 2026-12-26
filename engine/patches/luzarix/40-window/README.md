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
| `javascript-dialogs.patch` | `TabModalDialogManager::RunJavaScriptDialog()` (before the dialog runs or is held for a background tab), `RunBeforeUnloadDialog()` | `luzarix::hooks::NotifyDialogOpened()` / `NotifyBeforeUnloadDialog()`: lbc/1 `dialog.opened`; the API answers with `dialogs.answer` (an offscreen page's dialog has nobody to click it). Written from `engine/patches/specs/javascript_dialogs.py` |
| `login-dialogs.patch` | `LoginHandler::BuildViewAndNotify()` (the dialog of a server that asks for a name and a password) | `luzarix::hooks::NotifyLoginDialog()`: lbc/1 `dialog.opened` of kind `login`; the API answers with `dialogs.answer`. Written from `engine/patches/specs/login_dialogs.py`; check `engine/build/prompts_check.py` |
| `file-dialogs.patch` | `FileSelectHelper::RunFileChooser()` (before Chrome's dialog) | `luzarix::hooks::TakeFileDialog()`: the API gives the files (lbc/1 `element.files`); an offscreen host's dialog stays open there, unseen, instead of appearing on the desktop (`luzarix::input::UnseenDialog` takes the activation from the page's window as long). Written from `engine/patches/specs/file_dialogs.py` |
| `window-frame.patch` | `ScreenWin::GetSystemMetricsForScaleFactor()`, `ScreenWinHeadless` (screen in pixels, `GetSystemMetricsForDisplayId()`), `HWNDMessageHandlerHeadless` (client area, zoomed bounds, maximising at the start, leaving fullscreen) | nothing of ours: the sizes Windows gives a window on a monitor of that scale — the frame of a maximised window outside the screen, fullscreen over the taskbar, where a window that was maximised tells pages its size without the frame; a window without a frame (a menu) stands where it is. Written from `engine/patches/specs/window_frame.py`; check `engine/build/frame_check.py` |
| | `HWNDMessageHandlerHeadless` (`Show()`, `Hide()`, `CloseNow()`, `Activate()`, `Deactivate()`) | `luzarix::window::OffscreenActivation()`: one window of a profile is active, the one before it gets inactive, and the owner is next when it closes; no call to the desktop. Check `engine/build/focus_check.py` |
| `permission-prompts.patch` | `PermissionRequestManager::AddRequest()` | nothing of ours: Chrome's refusal of every request on a headless screen is taken out, the question is asked and told as lbc/1 `dialog.opened`. Written from `engine/patches/specs/permission_prompts.py`; check `engine/build/prompts_check.py` |
