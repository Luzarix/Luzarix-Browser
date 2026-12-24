// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_METHOD_GROUPS_H_
#define LUZARIX_BROWSER_CONTROL_METHOD_GROUPS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// The handlers of a page-level group of lba/1.
struct MethodGroup {
  bool (*serves)(std::string_view method);
  void (*dispatch)(ContextRegistry& registry,
                   std::string_view method,
                   const base::DictValue& params,
                   RpcReplyCallback reply,
                   RpcErrorCallback fail);
};

// The group that serves |method|, or null.
const MethodGroup* GroupOf(std::string_view method);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_METHOD_GROUPS_H_
