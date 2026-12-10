// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/device_memory_source.h"

#include <atomic>

namespace luzarix::hooks {

namespace {

constinit std::atomic<DeviceMemorySource> g_source{nullptr};

}  // namespace

void SetDeviceMemorySource(DeviceMemorySource source) {
  g_source.store(source, std::memory_order_release);
}

std::optional<float> DeviceMemoryFor(content::BrowserContext* context) {
  const DeviceMemorySource source = g_source.load(std::memory_order_acquire);
  return source ? source(context) : std::nullopt;
}

}  // namespace luzarix::hooks
