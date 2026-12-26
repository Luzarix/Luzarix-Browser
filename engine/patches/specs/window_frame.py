"""The anchored edits of `40-window/window-frame.patch`: an offscreen window has the sizes Windows gives a window on a
monitor of the model's scale. Headless Chromium multiplies the frame of a 100 % monitor (8 px at 125 % is 10, Windows
has 9), keeps a frame inside a maximised window (Windows puts it outside the screen), rounds the scaled screen up
twice (1707 px become 1708), leaves the taskbar's strip free in fullscreen, forgets there that the window was
maximised (pages see the frame's width less of such a window than of the screen), asks Windows for no metric of the
monitor's DPI (the frame stays 8 px at every scale), does not lay out a window again that was maximised at its start
and takes the client area of a window without a frame (a menu, a list of suggestions) for one at the screen's corner.

And one window of a desktop is active at a time, as Windows has it: headless Chromium lets each window believe it is
the active one, so a page keeps the focus while the popup of an extension or a permission request has it too."""

PATCH = "luzarix/40-window/window-frame.patch"

HANDLER = "ui/views/win/hwnd_message_handler_headless"

EDITS = {
    "ui/display/win/screen_win.cc": [
        ("  if (!PerProcessDPIAwarenessDisabledForTesting()) {\n    static const auto get_system_metrics_for_dpi",
         "  // Luzarix: also for the headless screen, which is made as in unit tests.\n"
         "  if (!PerProcessDPIAwarenessDisabledForTesting() || IsHeadless()) {\n"
         "    static const auto get_system_metrics_for_dpi"),
    ],
    "ui/display/win/screen_win_headless.cc": [
        ("  if (display.device_scale_factor() != 1.0f) {\n"
         "    bounds_in_pixels = gfx::ScaleToEnclosingRect(bounds_in_pixels,\n"
         "                                                 display.device_scale_factor());\n  }\n",
         "  if (display.device_scale_factor() != 1.0f) {\n"
         "    // Luzarix: rounded down, the way back to DIPs (which rounds up) gives the\n"
         "    // same size.\n"
         "    const float scale = display.device_scale_factor();\n"
         "    bounds_in_pixels =\n"
         "        gfx::Rect(gfx::ScaleToFlooredPoint(bounds_in_pixels.origin(), scale),\n"
         "                  gfx::ScaleToFlooredSize(bounds_in_pixels.size(), scale));\n  }\n"),
        ("  return base::ClampRound(::GetSystemMetrics(metric) *\n"
         "                          display.device_scale_factor());\n",
         "  // Luzarix: as Windows has it for the monitor's DPI, not a multiple.\n"
         "  return GetSystemMetricsForScaleFactor(display.device_scale_factor(), metric);\n"),
    ],
    f"{HANDLER}.cc": [
        ("#include <dwmapi.h>\n\n", "#include <dwmapi.h>\n\n#include <vector>\n\n#include \"base/functional/bind.h\"\n"),
        ('#include "base/trace_event/trace_event.h"\n',
         '#include "base/task/single_thread_task_runner.h"\n#include "base/trace_event/trace_event.h"\n'
         '#include "luzarix/browser/window/window_activation.h"\n'),
        ("  return bounds;\n}\n\n}  // namespace\n",
         "  return bounds;\n}\n\n"
         "// Luzarix: the windows in the order they were active (window_activation.h),\n"
         "// each known by its handler.\n"
         "luzarix::window::WindowId IdOf(const HWNDMessageHandlerHeadless* handler) {\n"
         "  return reinterpret_cast<luzarix::window::WindowId>(handler);\n}\n\n"
         "HWNDMessageHandlerHeadless* HandlerOf(luzarix::window::WindowId id) {\n"
         "  return reinterpret_cast<HWNDMessageHandlerHeadless*>(id);\n}\n\n"
         "// That of the window itself or of its nearest owner that is known to have one,\n"
         "// else a desktop for the first owner and what it owns.\n"
         "luzarix::window::WindowId DesktopOf(HWND window) {\n"
         "  HWND first = window;\n"
         "  for (HWND owner = window; owner; owner = ::GetWindow(owner, GW_OWNER)) {\n"
         "    first = owner;\n"
         "    if (const luzarix::window::WindowId known = luzarix::window::KnownDesktop(\n"
         "            reinterpret_cast<luzarix::window::WindowId>(owner))) {\n"
         "      return known;\n    }\n  }\n"
         "  return reinterpret_cast<luzarix::window::WindowId>(first);\n}\n\n"
         "bool IsOwnedBy(HWND window, HWND owner) {\n"
         "  while (window && window != owner) {\n    window = ::GetWindow(window, GW_OWNER);\n  }\n"
         "  return window != nullptr;\n}\n\n}  // namespace\n"),
        ("HWNDMessageHandlerHeadless::~HWNDMessageHandlerHeadless() = default;\n",
         "HWNDMessageHandlerHeadless::~HWNDMessageHandlerHeadless() {\n"
         "  luzarix::window::OffscreenActivation().Remove(IdOf(this));\n}\n\n"
         "void HWNDMessageHandlerHeadless::CloseNow() {\n"
         "  // Luzarix: Windows activates the next window when the active one goes.\n"
         "  is_closing_ = true;\n"
         "  auto weak_ptr = GetWeakPtr();\n  Deactivate();\n"
         "  if (weak_ptr) {\n    HWNDMessageHandler::CloseNow();\n  }\n}\n"),
        ("  if (!is_visible_) {\n    is_visible_ = true;\n",
         "  if (!is_visible_) {\n    is_visible_ = true;\n"
         "    // Luzarix: a window that does not get active now may do so later.\n"
         "    luzarix::window::OffscreenActivation().Add(IdOf(this), DesktopOf(hwnd()));\n"),
        ("  if (is_visible_) {\n    is_visible_ = false;\n",
         "  if (is_visible_) {\n    is_visible_ = false;\n"
         "    // Luzarix: a hidden window does not keep the focus. Not at once: the caller\n"
         "    // may still need this object, and other windows learn of it.\n"
         "    base::SingleThreadTaskRunner::GetCurrentDefault()->PostTask(\n"
         "        FROM_HERE, base::BindOnce(\n"
         "                       [](base::WeakPtr<HWNDMessageHandler> window) {\n"
         "                         if (window && !window->IsVisible()) {\n"
         "                           window->Deactivate();\n"
         "                         }\n"
         "                       },\n"
         "                       GetWeakPtr()));\n"),
        ("    is_active_ = true;\n    delegate_->HandleActivationChanged(/*active=*/true);\n  }\n}\n",
         "    // Luzarix: one window of a desktop is active at a time. As in Windows, the\n"
         "    // one that was learns of it first - and may change it again.\n"
         "    auto& activation = luzarix::window::OffscreenActivation();\n"
         "    if (HWNDMessageHandlerHeadless* const before = HandlerOf(\n"
         "            activation.Enter(IdOf(this), DesktopOf(hwnd())))) {\n"
         "      auto weak_ptr = GetWeakPtr();\n"
         "      before->SetActive(false);\n"
         "      if (!weak_ptr || is_active_ || !activation.IsActive(IdOf(this))) {\n"
         "        return;\n      }\n    }\n"
         "    SetActive(true);\n  }\n}\n"),
        ("  if (is_active_) {\n    is_active_ = false;\n"
         "    delegate_->HandleActivationChanged(/*active=*/false);\n  }\n}\n",
         "  if (is_active_) {\n"
         "    // Luzarix: another window is active then, if there is one.\n"
         "    if (HWNDMessageHandlerHeadless* const next = NextActive()) {\n"
         "      next->Activate();\n      return;\n    }\n"
         "    luzarix::window::OffscreenActivation().Leave(IdOf(this));\n"
         "    SetActive(false);\n  }\n}\n\n"
         "void HWNDMessageHandlerHeadless::SetActive(bool active) {\n"
         "  is_active_ = active;\n  delegate_->HandleActivationChanged(active);\n}\n\n"
         "HWNDMessageHandlerHeadless* HWNDMessageHandlerHeadless::NextActive() const {\n"
         "  std::vector<HWNDMessageHandlerHeadless*> next;\n"
         "  for (const luzarix::window::WindowId id :\n"
         "       luzarix::window::OffscreenActivation().After(IdOf(this))) {\n"
         "    HWNDMessageHandlerHeadless* const other = HandlerOf(id);\n"
         "    if (other->is_visible_ && !other->is_closing_ && !other->IsMinimized() &&\n"
         "        other->delegate_->CanActivate() && !IsOwnedBy(other->hwnd(), hwnd())) {\n"
         "      next.push_back(other);\n    }\n  }\n"
         "  // Windows activates the owner before any other window.\n"
         "  for (HWND owner = ::GetWindow(hwnd(), GW_OWNER); owner;\n"
         "       owner = ::GetWindow(owner, GW_OWNER)) {\n"
         "    for (HWNDMessageHandlerHeadless* const other : next) {\n"
         "      if (other->hwnd() == owner) {\n        return other;\n      }\n    }\n  }\n"
         "  return next.empty() ? nullptr : next.front();\n}\n"),
        ("    client_insets.set_left(client_rect.left - window_rect.left);\n",
         "    // Luzarix: Windows gives the client rectangle in the window's own\n"
         "    // coordinates.\n"
         "    ::MapWindowPoints(hwnd(), HWND_DESKTOP,\n"
         "                      reinterpret_cast<POINT*>(&client_rect), 2);\n\n"
         "    client_insets.set_left(client_rect.left - window_rect.left);\n"),
        ("  gfx::Rect bounds = GetZoomedWindowBounds();\n\n  auto weak_ptr = GetWeakPtr();\n\n"
         "  SetBoundsInternal(bounds, /*force_size_changed=*/false);\n",
         "  gfx::Rect bounds = GetZoomedWindowBounds();\n\n  auto weak_ptr = GetWeakPtr();\n\n"
         "  // Luzarix: the state alone changes the client area, which has no frame now.\n"
         "  SetBoundsInternal(bounds, /*force_size_changed=*/true);\n"),
        ("  gfx::Insets client_insets;\n  const int frame_thickness",
         "  // Luzarix: the frame of a maximized window lies outside the work area.\n"
         "  if (IsMaximized()) {\n    return bounds_;\n  }\n\n"
         "  gfx::Insets client_insets;\n  const int frame_thickness"),
        ("    if (window_state_ != WindowState::kMaximized) {\n      restored_bounds_ = bounds_;\n    }\n",
         "    maximized_before_fullscreen_ = window_state_ == WindowState::kMaximized;\n"
         "    if (window_state_ != WindowState::kMaximized) {\n      restored_bounds_ = bounds_;\n    }\n"),
        ("    window_state_ = WindowState::kNormal;\n\n    RestoreBounds();\n  }\n}\n",
         "    // Luzarix: a window that was maximized is so again.\n"
         "    if (maximized_before_fullscreen_) {\n"
         "      maximized_before_fullscreen_ = false;\n"
         "      window_state_ = WindowState::kMaximized;\n"
         "      SetBoundsInternal(GetZoomedWindowBounds(), /*force_size_changed=*/false);\n"
         "      return;\n    }\n\n"
         "    window_state_ = WindowState::kNormal;\n\n    RestoreBounds();\n  }\n}\n"),
        ("  if (bounds_ != bounds) {\n    bounds_ = bounds;\n"
         "    delegate_->HandleHeadlessWindowBoundsChanged(bounds);\n  }\n",
         "  bounds_ = bounds;\n\n"
         "  // Luzarix: Chromium takes the frame off the rectangle of a window that is\n"
         "  // maximized for Windows, and one that goes fullscreen from there still is,\n"
         "  // although it has no frame then.\n"
         "  gfx::Rect told = bounds;\n"
         "  if (IsFullscreen() && maximized_before_fullscreen_) {\n"
         "    told.Inset(ui::GetFrameThicknessFromScreenRect(bounds));\n  }\n"
         "  if (told_bounds_ != told) {\n"
         "    told_bounds_ = told;\n"
         "    delegate_->HandleHeadlessWindowBoundsChanged(told);\n  }\n"),
        ("gfx::Rect HWNDMessageHandlerHeadless::GetZoomedWindowBounds() {\n",
         "gfx::Rect HWNDMessageHandlerHeadless::GetZoomedWindowBounds() {\n"
         "  // Luzarix: the monitor's own pixels, all of them in fullscreen.\n"
         "  if (const auto monitor = display::win::GetScreenWinHeadless()\n"
         "                               ->MonitorInfoFromScreenRect(bounds_)) {\n"
         "    return gfx::Rect(window_state_ == WindowState::kFullscreen\n"
         "                         ? monitor->rcMonitor\n"
         "                         : monitor->rcWork);\n  }\n\n"),
    ],
    f"{HANDLER}.h": [
        ("  void Init(HWND parent, const gfx::Rect& bounds) override;\n",
         "  void Init(HWND parent, const gfx::Rect& bounds) override;\n"
         "  void CloseNow() override;  // Luzarix\n"),
        ("  void SetHeadlessWindowBounds(const gfx::Rect& bounds);\n",
         "  void SetHeadlessWindowBounds(const gfx::Rect& bounds);\n\n"
         "  // Luzarix: tells the window that it is, or is not, the active one.\n"
         "  void SetActive(bool active);\n\n"
         "  // Luzarix: the window that gets active after this one; null without one.\n"
         "  HWNDMessageHandlerHeadless* NextActive() const;\n"),
        ("  bool was_active_before_minimize_ = false;\n",
         "  bool was_active_before_minimize_ = false;\n"
         "  bool maximized_before_fullscreen_ = false;  // Luzarix\n"
         "  bool is_closing_ = false;                   // Luzarix\n"),
        ("  gfx::Rect bounds_;\n",
         "  gfx::Rect bounds_;\n  gfx::Rect told_bounds_;  // Luzarix: what the upper layers know\n"),
    ],
}
