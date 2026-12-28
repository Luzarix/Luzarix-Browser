// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_MODEL_SCREEN_H_
#define LUZARIX_BROWSER_WINDOW_MODEL_SCREEN_H_

#include <vector>

#include "luzarix/core/device_model.h"

namespace luzarix::window {

// The screens of an offscreen host come from its device model (row 4, B4-01):
// the first context's primary screen becomes the host's display — bounds and
// work area in CSS pixels, device pixel ratio, colour depth — and its refresh
// rate drives the frame clock of every window made afterwards; the model's
// other screens join as further displays (screen.isExtended, the Window
// Management API), and a built-in screen is marked internal. The host opens
// its context before any window, so no page ever sees another screen.
// A visible host keeps the real displays: only its pages are told of the
// model's screens (visible_screens.h). UI thread.
void ApplyModelScreens(const std::vector<core::ScreenModel>& screens);

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_MODEL_SCREEN_H_
