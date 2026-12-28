// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include <windows.h>

#include <algorithm>

#include "luzarix/browser/window/visible_screens.h"

namespace luzarix::window {

void LimitWindow(HWND window, const gfx::Size& largest, MINMAXINFO& limits) {
  if (!(::GetWindowLong(window, GWL_STYLE) & WS_THICKFRAME)) {
    return;
  }
  MONITORINFO monitor = {sizeof(monitor)};
  if (!::GetMonitorInfo(::MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
                        &monitor)) {
    return;
  }
  const RECT& work = monitor.rcWork;
  const LONG width = std::min<LONG>(largest.width(), work.right - work.left);
  const LONG height = std::min<LONG>(largest.height(), work.bottom - work.top);
  if (width == work.right - work.left && height == work.bottom - work.top) {
    return;
  }
  // Windows keeps the frame of a maximised window outside the screen.
  const UINT dpi = ::GetDpiForWindow(window);
  const LONG padding = ::GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
  const LONG frame_x = ::GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) + padding;
  const LONG frame_y = ::GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + padding;
  limits.ptMaxPosition = {work.left - monitor.rcMonitor.left - frame_x,
                          work.top - monitor.rcMonitor.top - frame_y};
  limits.ptMaxSize = {width + 2 * frame_x, height + 2 * frame_y};
  limits.ptMaxTrackSize = {
      std::min(limits.ptMaxTrackSize.x, limits.ptMaxSize.x),
      std::min(limits.ptMaxTrackSize.y, limits.ptMaxSize.y)};
}

}  // namespace luzarix::window
