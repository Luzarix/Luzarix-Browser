// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_DATA_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_DATA_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Whether |method| is `cookies.get`, `cookies.set`, `cookies.delete` or
// `storage.clear`.
bool IsDataMethod(std::string_view method);

// The cookies and stored data of an open context:
// - `cookies.get` {profile, urls?, domain?} → {cookies}: the context's cookies,
//   only those sent to one of |urls| and those of |domain| when given;
// - `cookies.set` {profile, cookies} → {count}: stores each cookie (replacing
//   one with the same name, domain, path and partition), counts those stored;
// - `cookies.delete` {profile, name?, domain?, path?} → {count};
// - `storage.clear` {profile, types, origins?} → {count}: clears the kinds of
//   data (for |origins| only when given; cookies and the HTTP cache of their
//   registrable domains), counts the kinds.
void DispatchDataMethod(ContextRegistry& registry,
                        std::string_view method,
                        const base::DictValue& params,
                        RpcReplyCallback reply,
                        RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_DATA_HANDLERS_H_
