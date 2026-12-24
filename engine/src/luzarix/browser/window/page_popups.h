// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_PAGE_POPUPS_H_
#define LUZARIX_BROWSER_WINDOW_PAGE_POPUPS_H_

#include <vector>

#include "base/memory/raw_ptr.h"
#include "ui/gfx/geometry/rect.h"

namespace aura {
class Window;
}

namespace content {
class RenderWidgetHostView;
}

namespace views {
class Widget;
}

namespace luzarix::window {

// Some of what a user sees over a page are windows of their own in front of
// it: pictures of the page do not hold them, and a pointer sent to the page
// does not reach them. The page has one itself - the list of a <select>, a date
// or colour picker, a data list -, the others are the browser's: the context
// menu, suggestions of autofill and passwords, bubbles of the toolbar and of
// extensions. Panels are parts of the browser's own window over the page: the
// find bar, a script's dialog, the question for a name and a password. A
// pointer sent to the page does reach them.
struct PagePopup {
  // Of the window's own host: a pointer enters there. Of a panel its window
  // inside the host of the page.
  raw_ptr<aura::Window> root;
  // Of the page's own popup; null for a window of the browser.
  raw_ptr<content::RenderWidgetHostView> view;
  // Of a window of the browser; null for the page's own.
  raw_ptr<views::Widget> widget;
  // On the screen, in DIPs.
  gfx::Rect bounds;
};

// What is open in front of |page| and takes the pointer, the lowest first.
// Nothing of the browser is in front of a page in the background.
std::vector<PagePopup> OpenPopups(content::RenderWidgetHostView* page);

// The panels open in front of |page|, the lowest first; all of them are under
// OpenPopups().
std::vector<PagePopup> OpenPanels(content::RenderWidgetHostView* page);

// The window of the page whose popup |window| is; else |window| itself.
const aura::Window* PageWindow(const aura::Window* window);

// The page's own popup is a window of this kind.
bool IsPopupWindow(const aura::Window* window);

// The popup window of the page window |page|, shown or not yet; null for none.
aura::Window* PopupWindow(const aura::Window* page);

// The windows |browser| owns, shown or not, that are platform windows of their
// own, the oldest first.
std::vector<views::Widget*> OwnedWindows(const views::Widget* browser);

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_PAGE_POPUPS_H_
