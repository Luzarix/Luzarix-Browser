// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/renderer_preferences_source.h"

#include <atomic>

namespace luzarix::hooks {

namespace {

constinit std::atomic<RendererPreferencesSource> g_source{nullptr};

}  // namespace

void SetRendererPreferencesSource(RendererPreferencesSource source) {
  g_source.store(source, std::memory_order_release);
}

void ApplyModelRendererPreferences(content::BrowserContext* context,
                                   blink::RendererPreferences& prefs) {
  if (const RendererPreferencesSource source =
          g_source.load(std::memory_order_acquire)) {
    source(context, prefs);
  }
}

}  // namespace luzarix::hooks
