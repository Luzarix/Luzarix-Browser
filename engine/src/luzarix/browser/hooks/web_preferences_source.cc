// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/web_preferences_source.h"

#include <atomic>

namespace luzarix::hooks {

namespace {

constinit std::atomic<WebPreferencesSource> g_source{nullptr};

}  // namespace

void SetWebPreferencesSource(WebPreferencesSource source) {
  g_source.store(source, std::memory_order_release);
}

void ApplyModelWebPreferences(content::BrowserContext* context,
                              blink::web_pref::WebPreferences& prefs) {
  if (const WebPreferencesSource source =
          g_source.load(std::memory_order_acquire)) {
    source(context, prefs);
  }
}

}  // namespace luzarix::hooks
