// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/protected_video.h"

#include <atomic>
#include <utility>

namespace luzarix::hooks {

namespace {

constinit std::atomic<decltype(ProtectedVideoSource::offer)> g_offer{nullptr};
constinit std::atomic<decltype(ProtectedVideoSource::make_keys)> g_make_keys{
    nullptr};

}  // namespace

void SetProtectedVideoSource(ProtectedVideoSource source) {
  g_offer.store(source.offer, std::memory_order_release);
  g_make_keys.store(source.make_keys, std::memory_order_release);
}

void OfferProtectedVideo(content::BrowserContext* context,
                         KeySystemCapabilities& capabilities) {
  if (const auto offer = g_offer.load(std::memory_order_acquire)) {
    offer(context, capabilities);
  }
}

bool TakeProtectedVideoKeys(content::BrowserContext* context,
                            const std::string& key_system,
                            const url::Origin& origin,
                            CreateCdmCallback& callback) {
  const auto make_keys = g_make_keys.load(std::memory_order_acquire);
  if (!make_keys || key_system != kHardwareProtectedVideo) {
    return false;
  }
  make_keys(context, origin, std::move(callback));
  return true;
}

}  // namespace luzarix::hooks
