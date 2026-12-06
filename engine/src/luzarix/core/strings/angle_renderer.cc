// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/strings/angle_renderer.h"

#include <string>
#include <string_view>

namespace luzarix::core {

std::string AngleRendererD3D11(std::string_view vendor,
                               std::string_view device,
                               uint16_t device_id) {
  // "0x%08X" of the PCI device id.
  std::string id = "0x0000";
  constexpr char kHex[] = "0123456789ABCDEF";
  for (int shift = 12; shift >= 0; shift -= 4) {
    id.push_back(std::string_view(kHex)[(device_id >> shift) & 0xf]);
  }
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
