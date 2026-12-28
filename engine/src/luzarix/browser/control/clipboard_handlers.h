// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CLIPBOARD_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_CLIPBOARD_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

// `clipboard.get`, `clipboard.set` over lbc/1 (docs/reference/api.md): the clipboard the
// profile's pages see.
namespace luzarix::control {

// An offscreen host keeps a clipboard of its own: what a page copies never
// reaches the computer's clipboard, and a page never reads what its user
// copied elsewhere. Called before anything asks for the clipboard. Visible
// windows use the computer's, as any browser on it.
void SetUpHostClipboard();

bool IsClipboardMethod(std::string_view method);

void DispatchClipboardMethod(ContextRegistry& registry,
                             std::string_view method,
                             const base::DictValue& params,
                             RpcReplyCallback reply,
                             RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CLIPBOARD_HANDLERS_H_
