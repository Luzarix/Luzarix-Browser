// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_EXTENSION_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_EXTENSION_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Whether |method| is one of `extensions.*`.
bool IsExtensionMethod(std::string_view method);

// The extensions of an open context (docs/reference/control.md, "Extensions"):
// - `extensions.list` {profile} → {extensions};
// - `extensions.install` {profile, package, enable, pin?} → the extension,
//   once Chrome's installer has moved the package in;
// - `extensions.update` {profile, extension, enabled?, pinned?} → the
//   extension;
// - `extensions.remove` {profile, extension} → {}, once its data are gone.
void DispatchExtensionMethod(ContextRegistry& registry,
                             std::string_view method,
                             const base::DictValue& params,
                             RpcReplyCallback reply,
                             RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_EXTENSION_HANDLERS_H_
