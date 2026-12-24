// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_NETWORK_LOG_H_
#define LUZARIX_BROWSER_CONTROL_NETWORK_LOG_H_

#include <string>
#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"
#include "third_party/blink/public/mojom/loader/resource_load_info.mojom-forward.h"

class GURL;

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

// `network.request` of a finished load of the page |page_id|, or of no page
// when it is empty. It is made of the record Chrome's renderers keep of every
// load anyway: no request is intercepted, and nothing takes another way
// because of the log. The record of a page's dedicated worker names it.
base::DictValue NetworkRequestValue(const std::string& profile_id,
                                    const std::string& page_id,
                                    const blink::mojom::ResourceLoadInfo& load);

// Whether |ctx| has the log on for |url|.
bool IsLogged(const OpenContext& ctx, const GURL& url);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_NETWORK_LOG_H_
