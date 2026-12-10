// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_MODEL_SCREEN_H_
#define LUZARIX_BROWSER_WINDOW_MODEL_SCREEN_H_

#include "luzarix/core/device_model.h"

namespace luzarix::window {

// The screen of an offscreen host comes from its device model (row 4, B4-01):
// the first context's primary screen becomes the host's display — bounds and
// work area in CSS pixels, device pixel ratio, colour depth — and its refresh
// rate drives the frame clock of every window made afterwards. The host
// opens its context before any window, so no page ever sees another screen.
// Visible hosts keep the real screens. UI thread.
void ApplyModelScreen(const core::ScreenModel& screen);

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_MODEL_SCREEN_H_
