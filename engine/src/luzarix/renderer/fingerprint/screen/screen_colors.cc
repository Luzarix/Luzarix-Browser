// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/fingerprint/screen/screen_colors.h"

#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

namespace {

// The primary screen of the model when `media_queries` follows it.
const core::ScreenModel* PrimaryScreen() {
  const core::DeviceModel* model = ModelFor("media_queries");
  return model && !model->screens.empty() ? &model->screens.front() : nullptr;
}

}  // namespace

std::optional<core::ColorGamut> ScreenColorGamut() {
  const core::ScreenModel* screen = PrimaryScreen();
  return screen ? std::optional<core::ColorGamut>(screen->gamut) : std::nullopt;
}

std::optional<bool> ScreenHighDynamicRange() {
  const core::ScreenModel* screen = PrimaryScreen();
  return screen ? std::optional<bool>(screen->hdr) : std::nullopt;
}

std::optional<int> ScreenBitsPerComponent() {
  const core::ScreenModel* screen = PrimaryScreen();
  if (!screen) {
    return std::nullopt;
  }
  return screen->color_depth >= 30 ? 10 : 8;
}

}  // namespace luzarix::fingerprint
