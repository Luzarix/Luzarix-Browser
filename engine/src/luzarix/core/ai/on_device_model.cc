// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/ai/on_device_model.h"

#include <algorithm>
#include <cstdint>

#include "luzarix/core/noise/seed.h"

namespace luzarix::core {

namespace {

// Gemini Nano's GPU backend needs strictly more than 4 GiB of video memory.
constexpr int kGpuMinVramMb = 4096;
// Chrome's `on_device_cpu_ram_threshold_mb` and
// `on_device_cpu_processor_count_threshold`.
constexpr int64_t kCpuMinMemoryMb = 15000;
constexpr int kCpuMinProcessors = 4;
// The model Chrome 159 downloads, in megabytes.
constexpr double kModelMegabytes = 4072;

}  // namespace

bool OnDeviceModelEligible(const DeviceModel& model) {
  if (model.gpu.vram_mb > kGpuMinVramMb) {
    return true;
  }
  return model.os.bitness == 64 &&
         int64_t{model.memory_gb} * 1024 >= kCpuMinMemoryMb &&
         model.cpu_cores >= kCpuMinProcessors;
}

double OnDeviceModelDownloadedShare(const std::array<uint8_t, 32>& seed,
                                    double seconds) {
  NoiseStream stream(Seed(seed), "on-device-model", "download");
  const double megabytes_per_second = 3 + stream.NextUnit() * 21;
  const double stall = 0.04 + stream.NextUnit() * 0.56;
  const double share =
      std::max(seconds, 0.0) * megabytes_per_second / kModelMegabytes;
  return std::min(share, stall);
}

}  // namespace luzarix::core
