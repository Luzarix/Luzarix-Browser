// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/device_model.h"

#include <cstdint>
#include <string>
#include <string_view>

namespace luzarix::core {

const KeyboardLayout& LayoutOf(const DeviceModel& model) {
  return model.keyboard_keys ? *model.keyboard_keys : AmericanLayout();
}

double NavigatorDeviceMemory(int memory_gb) {
  if (memory_gb <= 0) {
    return 2.0;
  }
  const int64_t memory_mb = static_cast<int64_t>(memory_gb) * 1024;
  int64_t lower = 1;
  while (lower * 2 <= memory_mb) {
    lower *= 2;
  }
  const int64_t upper = lower * 2;
  const int64_t nearest =
      (memory_mb - lower <= upper - memory_mb) ? lower : upper;
  const double gb = static_cast<double>(nearest) / 1024.0;
  if (gb > 32.0) {
    return 32.0;
  }
  return gb < 2.0 ? 2.0 : gb;
}

int NavigatorHardwareConcurrency(const DeviceModel& model) {
  return model.cpu_cores < 1 ? 1 : model.cpu_cores;
}

int EngineMajorVersion(const DeviceModel& model) {
  const std::string_view version = model.engine_version;
  int major = 0;
  size_t digits = 0;
  for (char c : version) {
    if (c == '.') {
      break;
    }
    if (c < '0' || c > '9' || digits == 4) {
      return 0;
    }
    major = major * 10 + (c - '0');
    ++digits;
  }
  return digits == 0 ? 0 : major;
}

int HostAnisotropy(const DeviceModel& model) {
  return SurfaceOn(model, "webgl") ? model.graphics_driver.anisotropic_filtering
                                   : 0;
}

bool SurfaceOn(const DeviceModel& model, std::string_view surface) {
  for (const std::string& disabled : model.disabled_surfaces) {
    if (disabled == surface) {
      return false;
    }
  }
  return true;
}

}  // namespace luzarix::core
