// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/fingerprint/process_model.h"

#include <atomic>
#include <utility>

#include "luzarix/renderer/fingerprint/locale/language.h"
#include "luzarix/renderer/fingerprint/locale/timezone.h"

namespace luzarix::fingerprint {

namespace {

// Set once, never freed: workers read it on their own threads.
constinit std::atomic<const core::DeviceModel*> g_model{nullptr};

}  // namespace

void SetProcessModel(core::DeviceModel model) {
  const core::DeviceModel* expected = nullptr;
  const auto* stored = new core::DeviceModel(std::move(model));
  if (!g_model.compare_exchange_strong(expected, stored,
                                       std::memory_order_acq_rel)) {
    delete stored;
    return;
  }
  ApplyDeliveredTimeZone();
  ApplyDeliveredLocale();
}

const core::DeviceModel* ModelFor(std::string_view surface) {
  const core::DeviceModel* model = g_model.load(std::memory_order_acquire);
  return model && core::SurfaceOn(*model, surface) ? model : nullptr;
}

}  // namespace luzarix::fingerprint
