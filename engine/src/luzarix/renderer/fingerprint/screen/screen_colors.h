// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_SCREEN_SCREEN_COLORS_H_
#define LUZARIX_RENDERER_FINGERPRINT_SCREEN_SCREEN_COLORS_H_

#include <optional>

#include "luzarix/core/device_model.h"

namespace luzarix::fingerprint {

// The `color-gamut` media feature of the model's primary screen (row 24);
// nullopt leaves Chrome's own (the display's colour spaces).
std::optional<core::ColorGamut> ScreenColorGamut();

// The `dynamic-range` and `video-dynamic-range` media features of the model's
// primary screen (row 24); nullopt leaves Chrome's own.
std::optional<bool> ScreenHighDynamicRange();

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_SCREEN_SCREEN_COLORS_H_
