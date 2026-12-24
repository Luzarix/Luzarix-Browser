// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_PDF_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_PDF_H_

#include "luzarix/browser/control/page_call.h"

namespace luzarix::control {

// `pages.pdf`: the page printed to PDF, as Chrome's "Save as PDF" prints it
// (the page gets the same `beforeprint` and `afterprint` events), without a
// dialog.
void PrintPage(PageCall call);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_PDF_H_
