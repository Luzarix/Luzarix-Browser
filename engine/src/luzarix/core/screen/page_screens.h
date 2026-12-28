// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_SCREEN_PAGE_SCREENS_H_
#define LUZARIX_CORE_SCREEN_PAGE_SCREENS_H_

#include <cstddef>
#include <optional>
#include <vector>

#include "luzarix/core/device_model.h"

namespace luzarix::core {

// A monitor of this computer, in DIPs of the virtual desktop.
struct Monitor {
  int left = 0;
  int top = 0;
  int width = 0;
  int height = 0;
  bool primary = false;
  // The page's window is on it.
  bool current = false;
};

// A screen a page is told of.
struct PageScreen {
  // |left| and |top| are where the monitor is that it stands for.
  ScreenModel screen;
  // Which of the monitors; absent for a screen that only the model has.
  std::optional<size_t> monitor;
};

// The screens a page in a window on the desktop is told of (row 4): those of
// |model| in the place of this computer's |monitors|. A window stays where it
// is on the desktop, so the monitor it is on and the primary one keep their
// corners and get a size of the model; other monitors are not told of. A model
// that has several screens, as one made after this computer, finds each at its
// corner, and its further screens are told of too. Empty for an empty model.
std::vector<PageScreen> PageScreens(const std::vector<ScreenModel>& model,
                                    const std::vector<Monitor>& monitors);

// A width and a height in DIPs.
struct WindowSize {
  int width = 0;
  int height = 0;
};

// The largest window the model's screen holds: its available area, or all of it
// in |fullscreen|. Absent for a model without a screen or with several, whose
// windows are as large as the monitor each is on.
std::optional<WindowSize> LargestWindow(const std::vector<ScreenModel>& model,
                                        bool fullscreen);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_SCREEN_PAGE_SCREENS_H_
