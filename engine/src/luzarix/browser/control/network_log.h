// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_NETWORK_LOG_H_
#define LUZARIX_BROWSER_CONTROL_NETWORK_LOG_H_

#include <string>
#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"
#include "third_party/blink/public/mojom/loader/resource_load_info.mojom-forward.h"

namespace luzarix::control {

// Whether |method| is `network.log.subscribe`.
bool IsNetworkLogMethod(std::string_view method);

// `network.log.subscribe` {profile, enabled, url_contains?}: turns the
// context's `network.request` events on or off. The service keeps apart what
// each of its clients asked for.
void DispatchNetworkLogMethod(ContextRegistry& registry,
                              std::string_view method,
                              const base::DictValue& params,
                              RpcReplyCallback reply,
                              RpcErrorCallback fail);

// `network.request` of a load the page |page_id| finished, made of what
// Chrome's renderers tell the browser about every load anyway: no request is
// intercepted, and nothing takes another way because of the log.
base::DictValue NetworkRequestValue(const std::string& profile_id,
                                    const std::string& page_id,
                                    const blink::mojom::ResourceLoadInfo& load);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_NETWORK_LOG_H_
