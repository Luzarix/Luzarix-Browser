// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Dispatches `pages.{list,open,navigate}` and `script.evaluate` on an open
// profile context; returns false when |method| belongs to another group.
bool DispatchPageMethod(ContextRegistry& registry,
                        std::string_view method,
                        const base::DictValue& params,
                        RpcReplyCallback reply,
                        RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_HANDLERS_H_
