// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_IMAGE_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_IMAGE_H_

#include "luzarix/browser/control/page_call.h"

namespace luzarix::control {

// `pages.screenshot`: a copy of the frame the page's window shows. Nothing is
// rendered for it, so the page sees no resize, no scroll and no extra frame.
void TakeScreenshot(PageCall call);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_IMAGE_H_
