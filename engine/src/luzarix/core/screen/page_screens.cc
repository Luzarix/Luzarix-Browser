// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/screen/page_screens.h"

namespace luzarix::core {

namespace {

// The screen of |model| that stands for |monitor|: the one at its corner, else
// one of its size, else the primary one.
size_t StandsFor(const std::vector<ScreenModel>& model,
                 const Monitor& monitor) {
  for (size_t i = 0; i < model.size(); ++i) {
    if (model[i].left == monitor.left && model[i].top == monitor.top) {
      return i;
    }
  }
  for (size_t i = 0; i < model.size(); ++i) {
    if (model[i].width == monitor.width && model[i].height == monitor.height) {
      return i;
    }
  }
  return 0;
}

}  // namespace

std::vector<PageScreen> PageScreens(const std::vector<ScreenModel>& model,
                                    const std::vector<Monitor>& monitors) {
  std::vector<PageScreen> told;
  if (model.empty()) {
    return told;
  }
  std::vector<bool> placed(model.size(), false);
  for (size_t i = 0; i < monitors.size(); ++i) {
    const Monitor& monitor = monitors[i];
    if (!monitor.primary && !monitor.current) {
      continue;
    }
    const size_t index = StandsFor(model, monitor);
    placed[index] = true;
    PageScreen screen{model[index], i};
    screen.screen.left = monitor.left;
    screen.screen.top = monitor.top;
    told.push_back(screen);
  }
  for (size_t i = 0; i < model.size(); ++i) {
    if (!placed[i]) {
      told.push_back({model[i], std::nullopt});
    }
  }
  return told;
}

std::optional<WindowSize> LargestWindow(const std::vector<ScreenModel>& model,
                                        bool fullscreen) {
  if (model.size() != 1 || model[0].width <= 0 || model[0].height <= 0) {
    return std::nullopt;
  }
  const ScreenModel& screen = model[0];
  if (fullscreen) {
    return WindowSize{screen.width, screen.height};
  }
  return WindowSize{
      screen.avail_width > 0 ? screen.avail_width : screen.width,
      screen.avail_height > 0 ? screen.avail_height : screen.height};
}

}  // namespace luzarix::core
