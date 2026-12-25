// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_WINDOW_FOCUS_H_
#define LUZARIX_BROWSER_INPUT_WINDOW_FOCUS_H_

namespace aura {
class WindowTreeHost;
}

namespace content {
class RenderWidgetHostView;
class WebContents;
}

namespace views {
class Widget;
}

namespace luzarix::input {

// Whether something in the window of |widget| has the focus: the platform
// window is the active one, whichever of its widgets is.
bool IsWindowActive(const views::Widget* widget);

// Makes the offscreen window of |widget| the active one of its profile; nothing
// for the active one, whose focus would leave what has it inside, and nothing
// for a shown window: that would take the focus from the user's desktop.
void ActivateWindow(views::Widget* widget);

// The window the keys for |page| go to: the active one of the page's browser
// window and of those over it, as a popup of an extension. When another window
// of the profile is active, or none, that of an offscreen page becomes it. The
// page's own popup (<select>, a date picker) and a menu never have the focus:
// the page's window hands them the keys. Null for a view without a window.
aura::WindowTreeHost* KeyboardHost(content::RenderWidgetHostView* page);

// Tells |page| and its browser window that the page is active and has the focus
// its window already has. A script's dialog answered through the API closes while
// the page is still held, so neither learns that the focus is back.
void ReturnPageFocus(content::WebContents* page);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_WINDOW_FOCUS_H_
