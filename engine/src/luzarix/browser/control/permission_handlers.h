// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PERMISSION_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_PERMISSION_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Whether |method| is `permissions.set`.
bool IsPermissionMethod(std::string_view method);

// `permissions.set` {profile, origin, name, state}: writes the origin's site
// setting, as the user does in Chrome's settings (`prompt` returns it to the
// browser's default).
void DispatchPermissionMethod(ContextRegistry& registry,
                              std::string_view method,
                              const base::DictValue& params,
                              RpcReplyCallback reply,
                              RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PERMISSION_HANDLERS_H_
