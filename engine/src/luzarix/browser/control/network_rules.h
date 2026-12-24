// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_NETWORK_RULES_H_
#define LUZARIX_BROWSER_CONTROL_NETWORK_RULES_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Whether |method| is `network.rules.set`.
bool IsNetworkRulesMethod(std::string_view method);

// `network.rules.set` {profile, rules}: replaces the context's request rules,
// answers with their number. A page keeps the way to the network it was loaded
// with: the first rules of a context count for the pages loaded after them.
void DispatchNetworkRulesMethod(ContextRegistry& registry,
                                std::string_view method,
                                const base::DictValue& params,
                                RpcReplyCallback reply,
                                RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_NETWORK_RULES_H_
