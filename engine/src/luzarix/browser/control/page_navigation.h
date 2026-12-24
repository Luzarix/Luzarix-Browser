// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_NAVIGATION_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_NAVIGATION_H_

#include "luzarix/browser/control/page_call.h"

// `pages.open`, `pages.navigate`, `pages.reload`, `pages.back` and
// `pages.forward` over lbc/1: they answer when the page has got as far as the
// call's `wait` says, or with why it did not.
namespace luzarix::control {

// |call.page| is null: the call makes the page.
void OpenPage(PageCall call);

void NavigatePage(PageCall call);
void ReloadPage(PageCall call);
void GoBack(PageCall call);
void GoForward(PageCall call);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_NAVIGATION_H_
