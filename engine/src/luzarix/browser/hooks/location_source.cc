// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/location_source.h"

#include <atomic>

#include "services/device/public/cpp/geolocation/location_provider.h"

namespace luzarix::hooks {

namespace {

constinit std::atomic<LocationProviderSource> g_source{nullptr};

}  // namespace

void SetLocationProviderSource(LocationProviderSource source) {
  g_source.store(source, std::memory_order_release);
}

std::unique_ptr<device::LocationProvider> ModelLocationProvider() {
  const LocationProviderSource source =
      g_source.load(std::memory_order_acquire);
  return source ? source() : nullptr;
}

}  // namespace luzarix::hooks
