// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/window_source.h"

#include <atomic>

namespace luzarix::hooks {

namespace {

constinit std::atomic<ModelWindowSource> g_source{nullptr};

}  // namespace

void SetModelWindowSource(ModelWindowSource source) {
  g_source.store(source, std::memory_order_release);
}

std::optional<ModelWindowBounds> ModelWindowFor(
    content::BrowserContext* context) {
  const ModelWindowSource source = g_source.load(std::memory_order_acquire);
  return source ? source(context) : std::nullopt;
}

}  // namespace luzarix::hooks
