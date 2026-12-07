// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_DEV_SHOWN_PAGE_H_
#define LUZARIX_BROWSER_DEV_SHOWN_PAGE_H_

namespace content {
class RenderWidgetHostView;
class WebContents;
}

namespace luzarix::dev {

// The view of the shown page: the main widget of a visible tab (null: none).
content::RenderWidgetHostView* ShownPageView();

// The visible tab's contents (null: none).
content::WebContents* ShownWebContents();

}  // namespace luzarix::dev

#endif  // LUZARIX_BROWSER_DEV_SHOWN_PAGE_H_
