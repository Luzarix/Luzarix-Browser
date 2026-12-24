// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_WINDOW_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_WINDOW_H_

#include "luzarix/browser/control/page_call.h"

// `pages.list`, `pages.close`, `pages.activate` and `pages.resize` over lbc/1:
// tabs and the windows they are in, changed as their user would.
namespace luzarix::control {

// |call.page| is null.
void ListPages(PageCall call);

void ClosePage(PageCall call);
void ActivatePage(PageCall call);
void ResizePage(PageCall call);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_WINDOW_H_
