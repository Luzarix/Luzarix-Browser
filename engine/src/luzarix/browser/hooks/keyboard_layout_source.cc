// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/keyboard_layout_source.h"

#include <atomic>

namespace luzarix::hooks {

namespace {

constinit std::atomic<KeyboardLayoutSource> g_source{nullptr};

}  // namespace

void SetKeyboardLayoutSource(KeyboardLayoutSource source) {
  g_source.store(source, std::memory_order_release);
}

std::optional<KeyboardLayoutMap> KeyboardLayoutMapFor(
    content::BrowserContext* context) {
  const KeyboardLayoutSource source = g_source.load(std::memory_order_acquire);
  return source ? source(context) : std::nullopt;
}

}  // namespace luzarix::hooks
