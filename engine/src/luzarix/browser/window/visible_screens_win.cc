// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include <windows.h>

#include <algorithm>

#include "luzarix/browser/window/visible_screens.h"

namespace luzarix::window {

int FrameOutside(HWND window) {
  const UINT dpi = ::GetDpiForWindow(window);
  const bool caption = ::GetWindowLong(window, GWL_STYLE) & WS_CAPTION;
  return ::GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) +
         ::GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi) - (caption ? 0 : 1);
}

gfx::Size MaximisedSize(HWND window,
                        const gfx::Size& largest,
                        const gfx::Size& work_area) {
  gfx::Size size = work_area;
  size.SetToMin(largest);
  const int frame = 2 * FrameOutside(window);
  const bool fills = size.width() + frame >= work_area.width() &&
                     size.height() + frame >= work_area.height();
  return fills ? work_area : size;
}

void LimitWindow(HWND window, const gfx::Size& largest, MINMAXINFO& limits) {
  if (!(::GetWindowLong(window, GWL_STYLE) & WS_THICKFRAME)) {
    return;
  }
  MONITORINFO monitor = {sizeof(monitor)};
  if (!::GetMonitorInfo(::MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
                        &monitor)) {
    return;
  }
  const gfx::Rect work(monitor.rcWork);
  gfx::Size most = work.size();
  most.SetToMin(largest);
  if (most == work.size()) {
    return;
  }
  const LONG frame = FrameOutside(window);
  const gfx::Size maximised = MaximisedSize(window, largest, work.size());
  limits.ptMaxPosition = {work.x() - monitor.rcMonitor.left - frame,
                          work.y() - monitor.rcMonitor.top - frame};
  limits.ptMaxSize = {maximised.width() + 2 * frame,
                      maximised.height() + 2 * frame};
  limits.ptMaxTrackSize = {
      std::min(limits.ptMaxTrackSize.x, most.width() + 2 * frame),
      std::min(limits.ptMaxTrackSize.y, most.height() + 2 * frame)};
}

}  // namespace luzarix::window
