// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/media/protected_video.h"

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <string_view>

namespace luzarix::core {

namespace {

// As ANGLE writes the number: eight digits, upper case.
constexpr std::string_view kHexDigits = "0123456789ABCDEF";

// The first NVIDIA card of the Pascal family (GP102).
constexpr uint32_t kFirstPascal = 0x1B00;

// AMD's Polaris cards: `disable_media_foundation_hardware_security` in
// gpu/config/gpu_driver_bug_list.json of Chromium 159 (entry 428).
constexpr std::array<uint32_t, 23> kPolaris = {
    0x67c7, 0x67df, 0x67ff, 0x6fdf, 0x67ef, 0x6981, 0x6987, 0x699f,
    0x67c2, 0x67d0, 0x6900, 0x6984, 0x67c0, 0x67c1, 0x67e0, 0x67e3,
    0x67e8, 0x67eb, 0x6980, 0x6985, 0x6986, 0x6995, 0x6997};

bool CardProtectsVideo(const GpuModel& gpu) {
  const uint32_t device = DeviceNumberOfRenderer(gpu.unmasked_renderer);
  if (device == 0) {
    return false;
  }
  const std::string_view vendor = gpu.unmasked_vendor;
  if (vendor.find("(NVIDIA)") != std::string_view::npos) {
    return device >= kFirstPascal;
  }
  if (vendor.find("(AMD)") != std::string_view::npos) {
    return std::find(kPolaris.begin(), kPolaris.end(), device) ==
           kPolaris.end();
  }
  return vendor.find("(Intel)") != std::string_view::npos;
}

}  // namespace

uint32_t DeviceNumberOfRenderer(std::string_view unmasked_renderer) {
  constexpr std::string_view kPrefix = "(0x";
  const size_t at = unmasked_renderer.find(kPrefix);
  if (at == std::string_view::npos) {
    return 0;
  }
  uint32_t number = 0;
  for (const char digit : unmasked_renderer.substr(at + kPrefix.size())) {
    if (digit == ')') {
      return number;
    }
    const size_t value = kHexDigits.find(digit);
    if (value == std::string_view::npos || number > 0xFFFF) {
      return 0;
    }
    number = number * 16 + static_cast<uint32_t>(value);
  }
  return 0;
}

bool OffersHardwareProtectedVideo(const DeviceModel& model) {
  return SurfaceOn(model, "eme") && model.os.name == OsName::kWindows &&
         model.os.version == "11" && model.os.arch == CpuArch::kX86_64 &&
         CardProtectsVideo(model.gpu);
}

}  // namespace luzarix::core
