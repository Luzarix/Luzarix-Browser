// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_DIALOG_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_DIALOG_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Reports a JavaScript or login dialog of a page of an open context, or the
// question before a site without HTTPS, as lbc/1 `dialog.opened` ({profile, page, kind, message, default_text?, origin?})
// through |emit|; |registry| must outlive StopReportingDialogs().
void ReportDialogs(ContextRegistry& registry, RpcEventCallback emit);
void StopReportingDialogs();

// Whether |method| is `dialogs.answer`.
bool IsDialogMethod(std::string_view method);

// `dialogs.answer` {profile, page?, accept, text?, username?, password?}:
// closes the page's open dialog as a click would (`text` is a prompt's answer),
// or else its login dialog, the question before a site without HTTPS, or its
// permission prompt.
void DispatchDialogMethod(ContextRegistry& registry,
                          std::string_view method,
                          const base::DictValue& params,
                          RpcReplyCallback reply,
                          RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_DIALOG_HANDLERS_H_
