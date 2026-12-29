// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include <windows.h>

#include <algorithm>
#include <cmath>

#include "luzarix/browser/window/attended_window.h"
#include "luzarix/browser/window/visible_screens.h"
#include "ui/display/win/screen_win.h"
#include "ui/gfx/geometry/size_conversions.h"

namespace luzarix::window {

namespace {

// The frame of a window in pixels on a monitor with |dpi|.
int FrameAt(UINT dpi) {
  return ::GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) +
         ::GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
}

bool HasCaption(HWND window) {
  return ::GetWindowLong(window, GWL_STYLE) & WS_CAPTION;
}

}  // namespace

int FrameOutside(HWND window) {
  return FrameAt(::GetDpiForWindow(window)) - (HasCaption(window) ? 0 : 1);
}

gfx::Rect FullscreenForPage(HWND window, const gfx::Rect& bounds) {
  const std::optional<gfx::Size> largest = LargestWindow(/*fullscreen=*/true);
  if (!largest || HasCaption(window)) {
    return bounds;
  }
  const auto [monitor, client, maximised] = PlaceOf(window);
  if (!maximised) {
    return bounds;
  }
  const float scale =
      display::win::GetScreenWin()->GetScaleFactorForHWND(window);
  const gfx::Size model = gfx::ScaleToFlooredSize(*largest, scale);
  // A size in DIPs is rounded: the monitor's own is up to one DIP beside it.
  const auto side = [scale](int of_model, int of_monitor) {
    return of_monitor - of_model < scale ? of_monitor : of_model;
  };
  gfx::Rect told(monitor.origin(),
                 gfx::Size(side(model.width(), monitor.width()),
                           side(model.height(), monitor.height())));
  told.Inset(
      FrameAt(static_cast<UINT>(std::lround(USER_DEFAULT_SCREEN_DPI * scale))));
  return told;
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
