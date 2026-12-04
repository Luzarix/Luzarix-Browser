// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/device_model.h"

#include <cstdint>
#include <string_view>

namespace luzarix::core {

double NavigatorDeviceMemory(int memory_gb) {
  if (memory_gb <= 0) {
    return 0.25;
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
  if (gb > 8.0) {
    return 8.0;
  }
  return gb < 0.25 ? 0.25 : gb;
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

}  // namespace luzarix::core
