// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Whether |method| is one of `pages.{list,open,navigate}` and
// `script.evaluate`.
bool IsPageMethod(std::string_view method);

// Serves those methods on an open profile context.
void DispatchPageMethod(ContextRegistry& registry,
                        std::string_view method,
                        const base::DictValue& params,
                        RpcReplyCallback reply,
                        RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_HANDLERS_H_
