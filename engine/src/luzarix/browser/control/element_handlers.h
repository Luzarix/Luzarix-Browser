// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_ELEMENT_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_ELEMENT_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Whether |method| belongs to the engine's part of the `element` group.
bool IsElementMethod(std::string_view method);

// The engine's part of acting on elements (docs/reference/control.md): `element.locate`
// says where an element is and how it can be reached, `element.files` answers
// the page's file dialog. The service makes the actions of lba/1 from them and
// from native input.
void DispatchElementMethod(ContextRegistry& registry,
                           std::string_view method,
                           const base::DictValue& params,
                           RpcReplyCallback reply,
                           RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_ELEMENT_HANDLERS_H_
