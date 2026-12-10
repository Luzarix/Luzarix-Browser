// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/model_screen.h"

#include "luzarix/browser/window/window_mode.h"
#include "ui/display/display.h"
#include "ui/display/headless/headless_screen_manager.h"
#include "ui/display/screen.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/geometry/size.h"
#include "ui/gfx/geometry/size_conversions.h"

namespace luzarix::window {

void ApplyModelScreen(const core::ScreenModel& screen) {
  if (!IsOffscreen() || !display::Screen::HasScreen() || screen.width <= 0 ||
      screen.height <= 0 || screen.dpr <= 0) {
    return;
  }
  SetModelRefreshRate(screen.refresh_hz);
  display::Display display = display::Screen::Get()->GetPrimaryDisplay();
  display.set_device_scale_factor(static_cast<float>(screen.dpr));
  display.set_bounds(
      gfx::Rect(screen.left, screen.top, screen.width, screen.height));
  display.set_size_in_pixels(gfx::ScaleToRoundedSize(
      gfx::Size(screen.width, screen.height), static_cast<float>(screen.dpr)));
  const int avail_width =
      screen.avail_width > 0 ? screen.avail_width : screen.width;
  const int avail_height =
      screen.avail_height > 0 ? screen.avail_height : screen.height;
  display.set_work_area(gfx::Rect(screen.avail_left, screen.avail_top,
                                  avail_width, avail_height));
  display.set_color_depth(screen.color_depth);
  display.set_depth_per_component(screen.color_depth >= 30 ? 10 : 8);
  display::HeadlessScreenManager::Get()->UpdateDisplay(display);
}

}  // namespace luzarix::window
