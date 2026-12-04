// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/strings/angle_renderer.h"

#include <cstdio>

namespace luzarix::core {

std::string AngleRendererD3D11(std::string_view vendor,
                               std::string_view device, uint16_t device_id) {
  char id[16];
  std::snprintf(id, sizeof(id), "0x%08X", static_cast<unsigned>(device_id));
  return "ANGLE (" + std::string(vendor) + ", " + std::string(device) + " (" +
         id + ") Direct3D11 vs_5_0 ps_5_0, D3D11)";
}

std::string AngleRendererMetal(std::string_view chip) {
  return "ANGLE (Apple, ANGLE Metal Renderer: " + std::string(chip) +
         ", Unspecified Version)";
}

std::string AngleUnmaskedVendor(std::string_view vendor) {
  return "Google Inc. (" + std::string(vendor) + ")";
}

}  // namespace luzarix::core
