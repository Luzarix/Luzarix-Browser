// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_NETWORK_RULES_H_
#define LUZARIX_BROWSER_CONTROL_NETWORK_RULES_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"
#include "mojo/public/cpp/bindings/pending_remote.h"
#include "services/network/public/mojom/network_context.mojom-forward.h"

namespace content {
class BrowserContext;
}

namespace luzarix::control {

// Whether |method| is `network.rules.set`.
bool IsNetworkRulesMethod(std::string_view method);

// `network.rules.set` {profile, rules}: replaces the context's request rules,
// answers with their number. A page keeps the way to the network it was loaded
// with: the first rules of a context count for the pages loaded after them.
// Running service workers are stopped then, or they would answer such a page
// past the rules; Chrome starts them again with their next event.
void DispatchNetworkRulesMethod(ContextRegistry& registry,
                                std::string_view method,
                                const base::DictValue& params,
                                RpcReplyCallback reply,
                                RpcErrorCallback fail);

// The rules of |context| for a web socket of a shared or service worker; null
// without rules (hooks::SetWorkerSocketSource()).
mojo::PendingRemote<network::mojom::TrustedHeaderClient> RulesOfWorkerSocket(
    content::BrowserContext* context);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_NETWORK_RULES_H_
