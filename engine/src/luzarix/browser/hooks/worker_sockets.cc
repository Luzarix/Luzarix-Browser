// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/worker_sockets.h"

#include <atomic>

#include "services/network/public/mojom/network_context.mojom.h"

namespace luzarix::hooks {

namespace {

constinit std::atomic<WorkerSocketSource> g_source{nullptr};

}  // namespace

void SetWorkerSocketSource(WorkerSocketSource source) {
  g_source.store(source, std::memory_order_release);
}

mojo::PendingRemote<network::mojom::TrustedHeaderClient>
HeaderClientOfWorkerSocket(content::BrowserContext* context) {
  const WorkerSocketSource source = g_source.load(std::memory_order_acquire);
  return source ? source(context)
                : mojo::PendingRemote<network::mojom::TrustedHeaderClient>();
}

}  // namespace luzarix::hooks
