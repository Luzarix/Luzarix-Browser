// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/fingerprint/locale/language.h"

#include <atomic>

#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

namespace {

constinit std::atomic<LocaleApplier> g_applier{nullptr};

}  // namespace

void WhenLocaleDelivered(LocaleApplier applier) {
  g_applier.store(applier, std::memory_order_release);
  ApplyDeliveredLocale();
}

void ApplyDeliveredLocale() {
  const LocaleApplier applier = g_applier.load(std::memory_order_acquire);
  const core::DeviceModel* model = ModelFor("locale");
  if (applier && model && !model->languages.empty()) {
    applier(model->languages.front());
  }
}

}  // namespace luzarix::fingerprint
