// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_LOOKUP_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_LOOKUP_H_

#include <string>

class BrowserWindowInterface;

namespace content {
class WebContents;
}

namespace luzarix::control {

struct OpenContext;

// The tabbed window of a context's profile, or null.
BrowserWindowInterface* FindContextWindow(OpenContext& ctx);

// The same, or a new window shown the way the host shows its windows. Null when
// none can be made.
BrowserWindowInterface* EnsureContextWindow(OpenContext& ctx);

// The window |page| is a tab of (pop-ups have windows of their own), or null.
BrowserWindowInterface* FindPageWindow(OpenContext& ctx,
                                       const content::WebContents* page);

// The page |page_id| of |ctx| (lbc/1 `page`), the active one when |page_id|
// is null or empty; null when it is not one of the context's open tabs.
content::WebContents* ResolvePage(OpenContext& ctx, const std::string* page_id);

// Whether |contents| is the active tab of its window.
bool IsActiveTab(OpenContext& ctx, content::WebContents* contents);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_LOOKUP_H_
