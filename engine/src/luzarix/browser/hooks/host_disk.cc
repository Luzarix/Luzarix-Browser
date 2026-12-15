// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/host_disk.h"

#include <atomic>

namespace luzarix::hooks {

namespace {

// 0: not set; the quota manager asks from any thread.
constinit std::atomic<int64_t> g_disk_bytes{0};

}  // namespace

void SetHostDiskBytes(std::optional<int64_t> bytes) {
  g_disk_bytes.store(bytes.value_or(0), std::memory_order_release);
}

std::optional<int64_t> HostDiskBytes() {
  const int64_t bytes = g_disk_bytes.load(std::memory_order_acquire);
  return bytes > 0 ? std::optional<int64_t>(bytes) : std::nullopt;
}

}  // namespace luzarix::hooks
