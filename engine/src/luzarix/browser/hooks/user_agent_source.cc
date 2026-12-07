// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/user_agent_source.h"

#include <atomic>

namespace luzarix::hooks {

namespace {

constinit std::atomic<UserAgentSource> g_source{nullptr};

}  // namespace

void SetUserAgentSource(UserAgentSource source) {
  g_source.store(source, std::memory_order_release);
}

std::optional<std::string> UserAgentFor(content::BrowserContext* context) {
  const UserAgentSource source = g_source.load(std::memory_order_acquire);
  return source ? source(context).user_agent : std::nullopt;
}

std::optional<blink::UserAgentMetadata> UserAgentMetadataFor(
    content::BrowserContext* context) {
  const UserAgentSource source = g_source.load(std::memory_order_acquire);
  return source ? source(context).metadata : std::nullopt;
}

}  // namespace luzarix::hooks
