// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_TRACER_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_TRACER_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Whether |method| belongs to the `tracer` group of lba/1.
bool IsTracerMethod(std::string_view method);

// Serves `tracer.snapshot` (the lbt/1 page model of a page, `scope`
// `interactive` or `full`, format `json`) with a revision that grows per
// page; the other methods of the group answer `not_supported` until their
// work units (WU-B5-03: at_point, query, diff, watch; WU-B5-05: text form and
// marks).
void DispatchTracerMethod(ContextRegistry& registry,
                          std::string_view method,
                          const base::DictValue& params,
                          RpcReplyCallback reply,
                          RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_TRACER_HANDLERS_H_
