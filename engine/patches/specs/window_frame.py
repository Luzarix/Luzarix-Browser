"""The anchored edits of `40-window/window-frame.patch`: an offscreen window has the sizes Windows gives a window on a
monitor of the model's scale. Headless Chromium multiplies the frame of a 100 % monitor (8 px at 125 % is 10, Windows
has 9), keeps a frame inside a maximised window (Windows puts it outside the screen), rounds the scaled screen up
twice (1707 px become 1708), leaves the taskbar's strip free in fullscreen, forgets there that the window was
maximised (pages see the frame's width less of such a window than of the screen), asks Windows for no metric of the
monitor's DPI (the frame stays 8 px at every scale), does not lay out a window again that was maximised at its start
and takes the client area of a window without a frame (a menu, a list of suggestions) for one at the screen's corner.

And one window of a desktop is active at a time, as Windows has it: headless Chromium lets each window believe it is
the active one, so a page keeps the focus while the popup of an extension or a permission request has it too. The base
class keeps account of them (`attended_windows.py`)."""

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
        ("#include <dwmapi.h>\n\n", "#include <dwmapi.h>\n\n#include \"luzarix/browser/window/window_activation.h\"\n"),
        ("  if (!is_visible_) {\n    is_visible_ = true;\n",
         "  if (!is_visible_) {\n    is_visible_ = true;\n"
         "    // Luzarix: a window that does not get active now may do so later.\n"
         "    luzarix::window::AllTopWindows().Add(*this);\n"),
        ("  if (is_visible_) {\n    is_visible_ = false;\n",
         "  if (is_visible_) {\n    is_visible_ = false;\n"
         "    luzarix::window::LeaveWhenHidden(Handle());  // Luzarix\n"),
        ("    is_active_ = true;\n    delegate_->HandleActivationChanged(/*active=*/true);\n  }\n}\n",
         "    // Luzarix: one window of a desktop is active at a time.\n"
         "    luzarix::window::AllTopWindows().Activate(*this);\n  }\n}\n"),
        ("    is_active_ = false;\n    delegate_->HandleActivationChanged(/*active=*/false);\n  }\n}\n",
         "    // Luzarix: another window gets active, if there is one.\n"
         "    luzarix::window::AllTopWindows().Deactivate(*this);\n  }\n}\n\n"
         "bool HWNDMessageHandlerHeadless::MayBeActive() const {\n"
         "  return is_visible_ && !IsMinimized() && delegate_->CanActivate();\n}\n\n"
         "void HWNDMessageHandlerHeadless::TellActive(bool active) {\n"
         "  is_active_ = active;\n  HWNDMessageHandler::TellActive(active);\n}\n"),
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
        ("  void SetHeadlessWindowBounds(const gfx::Rect& bounds);\n",
         "  void SetHeadlessWindowBounds(const gfx::Rect& bounds);\n\n"
         "  // Luzarix: luzarix::window::TopWindow:\n"
         "  bool MayBeActive() const override;\n"
         "  void TellActive(bool active) override;\n"),
        ("  bool was_active_before_minimize_ = false;\n",
         "  bool was_active_before_minimize_ = false;\n"
         "  bool maximized_before_fullscreen_ = false;  // Luzarix\n"),
        ("  gfx::Rect bounds_;\n",
         "  gfx::Rect bounds_;\n  gfx::Rect told_bounds_;  // Luzarix: what the upper layers know\n"),
    ],
}
