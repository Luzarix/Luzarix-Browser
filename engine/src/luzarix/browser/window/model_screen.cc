// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/model_screen.h"

#include <cstdint>
#include <utility>

#include "base/containers/flat_set.h"
#include "base/no_destructor.h"
#include "luzarix/browser/window/visible_screens.h"
#include "luzarix/browser/window/window_mode.h"
#include "ui/display/display.h"
#include "ui/display/headless/headless_screen_manager.h"
#include "ui/display/screen.h"
#include "ui/display/types/display_constants.h"
#include "ui/display/util/display_util.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/geometry/size.h"
#include "ui/gfx/geometry/size_conversions.h"

namespace luzarix::window {

namespace {

bool Usable(const core::ScreenModel& screen) {
  return screen.width > 0 && screen.height > 0 && screen.dpr > 0;
}

// |display| with the bounds, work area and colour depth of |screen|, in CSS
// pixels (DIPs) of the virtual desktop.
void Describe(const core::ScreenModel& screen, display::Display& display) {
  const float dpr = static_cast<float>(screen.dpr);
  display.set_device_scale_factor(dpr);
  display.set_bounds(
      gfx::Rect(screen.left, screen.top, screen.width, screen.height));
  display.set_size_in_pixels(
      gfx::ScaleToRoundedSize(gfx::Size(screen.width, screen.height), dpr));
  const int avail_width =
      screen.avail_width > 0 ? screen.avail_width : screen.width;
  const int avail_height =
      screen.avail_height > 0 ? screen.avail_height : screen.height;
  display.set_work_area(gfx::Rect(screen.left + screen.avail_left,
                                  screen.top + screen.avail_top, avail_width,
                                  avail_height));
  display.set_color_depth(screen.color_depth);
  display.set_depth_per_component(screen.color_depth >= 30 ? 10 : 8);
}

// The displays added for the model's other screens; a later model replaces
// them.
std::vector<int64_t>& AddedDisplays() {
  static base::NoDestructor<std::vector<int64_t>> ids;
  return *ids;
}

}  // namespace

void ApplyModelScreens(const std::vector<core::ScreenModel>& screens) {
  if (screens.empty() || !Usable(screens.front())) {
    return;
  }
  if (!IsOffscreen()) {
    SetVisibleScreens(screens);
    return;
  }
  if (!display::Screen::HasScreen()) {
    return;
  }
  SetModelRefreshRate(screens.front().refresh_hz);
  display::HeadlessScreenManager* manager = display::HeadlessScreenManager::Get();
  for (const int64_t id : AddedDisplays()) {
    manager->RemoveDisplay(id);
  }
  AddedDisplays().clear();
  base::flat_set<int64_t> internal;
  // The other screens first: adding a display rebuilds every display from
  // the headless monitor table, which still holds the start screen for the
  // primary one.
  for (size_t i = 1; i < screens.size(); ++i) {
    if (!Usable(screens[i])) {
      continue;
    }
    display::Display other;
    Describe(screens[i], other);
    const int64_t id = manager->AddDisplay(other);
    if (id == display::kInvalidDisplayId) {
      continue;
    }
    AddedDisplays().push_back(id);
    if (screens[i].internal) {
      internal.insert(id);
    }
  }
  display::Display primary = display::Screen::Get()->GetPrimaryDisplay();
  Describe(screens.front(), primary);
  if (screens.front().internal) {
    internal.insert(primary.id());
  }
  display::SetInternalDisplayIds(std::move(internal));
  manager->UpdateDisplay(primary);
}

}  // namespace luzarix::window
