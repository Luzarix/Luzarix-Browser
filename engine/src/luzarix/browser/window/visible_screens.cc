// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/visible_screens.h"

#include <cstdint>
#include <utility>

#include "base/no_destructor.h"
#include "luzarix/browser/window/window_mode.h"
#include "luzarix/core/screen/page_screens.h"
#include "ui/display/display.h"
#include "ui/display/mojom/screen_orientation.mojom-shared.h"
#include "ui/display/screen.h"
#include "ui/display/screen_info.h"
#include "ui/display/screen_infos.h"

namespace luzarix::window {

namespace {

// Ids of screens only the model has; Windows' displays have hashes of 32 bits.
constexpr int64_t kFirstModelDisplayId = int64_t{1} << 40;

std::vector<core::ScreenModel>& Screens() {
  static base::NoDestructor<std::vector<core::ScreenModel>> screens;
  return *screens;
}

std::vector<core::Monitor> MonitorsOf(const display::ScreenInfos& infos) {
  std::vector<core::Monitor> monitors;
  for (const display::ScreenInfo& info : infos.screen_infos) {
    monitors.push_back({info.rect.x(), info.rect.y(), info.rect.width(),
                        info.rect.height(), info.is_primary,
                        info.display_id == infos.current_display_id});
  }
  return monitors;
}

// |info| with everything a page can read of a screen from |screen|.
void Describe(const core::ScreenModel& screen, display::ScreenInfo& info) {
  info.rect = gfx::Rect(screen.left, screen.top, screen.width, screen.height);
  info.available_rect =
      gfx::Rect(screen.left + screen.avail_left, screen.top + screen.avail_top,
                screen.avail_width > 0 ? screen.avail_width : screen.width,
                screen.avail_height > 0 ? screen.avail_height : screen.height);
  info.depth = screen.color_depth;
  info.depth_per_component = screen.color_depth >= 30 ? 10 : 8;
  info.orientation_type =
      screen.width >= screen.height
          ? display::mojom::ScreenOrientation::kLandscapePrimary
          : display::mojom::ScreenOrientation::kPortraitPrimary;
  info.orientation_angle = 0;
  info.is_internal = screen.internal;
  // The name of the owner's monitor; an offscreen host has none either.
  info.label.clear();
}

}  // namespace

void SetVisibleScreens(std::vector<core::ScreenModel> screens) {
  Screens() = std::move(screens);
}

void DescribeForPage(display::ScreenInfos& infos) {
  if (IsOffscreen() || infos.screen_infos.empty()) {
    return;
  }
  const std::vector<core::PageScreen> told =
      core::PageScreens(Screens(), MonitorsOf(infos));
  if (told.empty()) {
    return;
  }
  std::vector<display::ScreenInfo> described;
  for (const core::PageScreen& screen : told) {
    display::ScreenInfo info = screen.monitor
                                   ? infos.screen_infos[*screen.monitor]
                                   : infos.current();
    if (!screen.monitor) {
      info.display_id =
          kFirstModelDisplayId + static_cast<int64_t>(described.size());
      info.device_scale_factor = static_cast<float>(screen.screen.dpr);
      info.is_primary = false;
    }
    Describe(screen.screen, info);
    info.is_extended = told.size() > 1;
    described.push_back(std::move(info));
  }
  infos.screen_infos = std::move(described);
}

std::optional<gfx::Size> LargestWindow(bool fullscreen) {
  if (IsOffscreen()) {
    return std::nullopt;
  }
  const std::optional<core::WindowSize> largest =
      core::LargestWindow(Screens(), fullscreen);
  return largest ? std::optional(gfx::Size(largest->width, largest->height))
                 : std::nullopt;
}

gfx::Size WithinModelScreen(const gfx::Size& size, bool fullscreen) {
  gfx::Size within = size;
  if (const std::optional<gfx::Size> largest = LargestWindow(fullscreen)) {
    within.SetToMin(*largest);
  }
  return within;
}

gfx::Rect PageWithin(const gfx::Rect& view, bool fullscreen) {
  gfx::Rect page = view;
  if (fullscreen) {
    page.ClampToCenteredSize(WithinModelScreen(view.size(), true));
  } else if (const std::optional<gfx::Size> largest = LargestWindow(false)) {
    page.Intersect(gfx::Rect(*largest));
  }
  return page;
}

gfx::Rect OnMonitor(const gfx::Rect& bounds) {
  gfx::Rect moved = bounds;
  if (LargestWindow() && display::Screen::HasScreen()) {
    moved.AdjustToFit(
        display::Screen::Get()->GetDisplayMatching(bounds).work_area());
  }
  return moved;
}

}  // namespace luzarix::window
