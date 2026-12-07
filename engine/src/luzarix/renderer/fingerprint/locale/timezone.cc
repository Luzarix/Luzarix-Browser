// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/fingerprint/locale/timezone.h"

#include <atomic>

#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

namespace {

constinit std::atomic<TimeZoneApplier> g_applier{nullptr};

}  // namespace

void WhenTimeZoneDelivered(TimeZoneApplier applier) {
  g_applier.store(applier, std::memory_order_release);
  ApplyDeliveredTimeZone();
}

void ApplyDeliveredTimeZone() {
  const TimeZoneApplier applier = g_applier.load(std::memory_order_acquire);
  const core::DeviceModel* model = ModelFor("timezone");
  if (applier && model && !model->timezone.empty()) {
    applier(model->timezone);
  }
}

}  // namespace luzarix::fingerprint
