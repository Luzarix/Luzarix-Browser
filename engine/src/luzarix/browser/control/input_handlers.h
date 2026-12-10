// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_INPUT_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_INPUT_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Dispatches `input.mouse / key / text / wheel` and `input.schedule` (the
// shapes of lba/1's input group) to a page's window as native input
// (//luzarix/browser/input, spike A-03): trusted, complete event sequences,
// keys on the layout of the context's model. A schedule plays each event at
// its `at_ms` from the start.
bool IsInputMethod(std::string_view method);

void DispatchInputMethod(ContextRegistry& registry,
                         std::string_view method,
                         const base::DictValue& params,
                         RpcReplyCallback reply,
                         RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_INPUT_HANDLERS_H_
