// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_WORKER_SOCKETS_H_
#define LUZARIX_BROWSER_HOOKS_WORKER_SOCKETS_H_

#include "mojo/public/cpp/bindings/pending_remote.h"
#include "services/network/public/mojom/network_context.mojom-forward.h"

namespace content {
class BrowserContext;
}

// The request rules of a context for the web sockets of its shared and service
// workers: Chrome asks its header service only about sockets that belong to a
// frame. No dependency on content.
namespace luzarix::hooks {

using WorkerSocketSource =
    mojo::PendingRemote<network::mojom::TrustedHeaderClient> (*)(
        content::BrowserContext* context);

// Installed once by the browser component at start.
void SetWorkerSocketSource(WorkerSocketSource source);

// Null when no source is installed or |context| has no rules.
mojo::PendingRemote<network::mojom::TrustedHeaderClient>
HeaderClientOfWorkerSocket(content::BrowserContext* context);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_WORKER_SOCKETS_H_
