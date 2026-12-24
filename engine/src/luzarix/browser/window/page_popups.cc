// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/page_popups.h"

#include <windows.h>

#include <cstddef>
#include <memory>

#include "content/public/browser/render_widget_host.h"
#include "content/public/browser/render_widget_host_iterator.h"
#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/core/frames/window_stack.h"
#include "ui/aura/client/transient_window_client.h"
#include "ui/aura/client/window_types.h"
#include "ui/aura/env.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/base/ui_base_types.h"
#include "ui/views/widget/desktop_aura/desktop_native_widget_aura.h"
#include "ui/views/widget/widget.h"

namespace luzarix::window {

namespace {

// The view whose window is |window|; null when it has none (a menu of the
// browser itself).
content::RenderWidgetHostView* ViewOf(const aura::Window* window) {
  std::unique_ptr<content::RenderWidgetHostIterator> hosts =
      content::RenderWidgetHost::GetRenderWidgetHosts();
  while (content::RenderWidgetHost* host = hosts->GetNextHost()) {
    content::RenderWidgetHostView* view = host->GetView();
    if (view && view->GetNativeView() == window) {
      return view;
    }
  }
  return nullptr;
}

bool IsOwnedBy(const views::Widget* widget, const views::Widget* owner) {
  for (const views::Widget* parent = widget->parent(); parent;
       parent = parent->parent()) {
    if (parent == owner) {
      return true;
    }
  }
  return false;
}

// Some windows are only looked at - the address of a link in the corner, the
// notice of a page in fullscreen -: the pointer goes through them.
bool TakesPointer(aura::WindowTreeHost* host) {
  return (::GetWindowLongPtr(host->GetAcceleratedWidget(), GWL_EXSTYLE) &
          WS_EX_TRANSPARENT) == 0;
}

}  // namespace

std::vector<PagePopup> OpenPopups(content::RenderWidgetHostView* page) {
  aura::Window* const window = page ? page->GetNativeView() : nullptr;
  if (!window) {
    return {};
  }
  // In the order they opened.
  std::vector<PagePopup> open;
  std::vector<int> levels;
  if (aura::Window* own = PopupWindow(window); own && own->IsVisible()) {
    if (content::RenderWidgetHostView* view = ViewOf(own)) {
      open.push_back(
          {own->GetRootWindow(), view, nullptr, view->GetViewBounds()});
      levels.push_back(static_cast<int>(ui::ZOrderLevel::kFloatingWindow));
    }
  }
  if (window->IsVisible()) {
    for (views::Widget* widget :
         OwnedWindows(views::Widget::GetTopLevelWidgetForNativeView(window))) {
      aura::Window* const root = widget->GetNativeWindow()->GetRootWindow();
      if (widget->IsVisible() && TakesPointer(root->GetHost())) {
        open.push_back({root, nullptr, widget, root->GetBoundsInScreen()});
        levels.push_back(static_cast<int>(widget->GetZOrderLevel()));
      }
    }
  }
  std::vector<PagePopup> stack;
  for (const size_t at : core::frames::StackingOrder(levels)) {
    stack.push_back(open[at]);
  }
  return stack;
}

std::vector<PagePopup> OpenPanels(content::RenderWidgetHostView* page) {
  aura::Window* const window = page ? page->GetNativeView() : nullptr;
  views::Widget* const browser =
      window && window->IsVisible()
          ? views::Widget::GetTopLevelWidgetForNativeView(window)
          : nullptr;
  std::vector<PagePopup> panels;
  if (!browser) {
    return panels;
  }
  // The children lie over each other in their order.
  for (aura::Window* child : browser->GetNativeView()->children()) {
    views::Widget* const widget = views::Widget::GetWidgetForNativeView(child);
    if (widget && widget != browser && widget->IsVisible()) {
      panels.push_back(
          {child, nullptr, widget, widget->GetWindowBoundsInScreen()});
    }
  }
  return panels;
}

const aura::Window* PageWindow(const aura::Window* window) {
  aura::client::TransientWindowClient* client =
      aura::client::GetTransientWindowClient();
  const aura::Window* parent = client && IsPopupWindow(window)
                                   ? client->GetTransientParent(window)
                                   : nullptr;
  return parent ? parent : window;
}

bool IsPopupWindow(const aura::Window* window) {
  return window->GetType() == aura::client::WINDOW_TYPE_MENU;
}

aura::Window* PopupWindow(const aura::Window* page) {
  aura::client::TransientWindowClient* client =
      aura::client::GetTransientWindowClient();
  if (!client || !page) {
    return nullptr;
  }
  for (aura::Window* child : client->GetTransientChildren(page)) {
    if (IsPopupWindow(child)) {
      return child;
    }
  }
  return nullptr;
}

std::vector<views::Widget*> OwnedWindows(const views::Widget* browser) {
  std::vector<views::Widget*> owned;
  if (!browser) {
    return owned;
  }
  // The hosts come in the order they were made.
  for (aura::WindowTreeHost* host :
       aura::Env::GetInstance()->window_tree_hosts()) {
    // A host may outlive its widget for a moment.
    views::DesktopNativeWidgetAura* const native =
        views::DesktopNativeWidgetAura::ForWindow(host->window());
    views::Widget* const widget =
        native ? views::Widget::GetWidgetForNativeView(native->content_window())
               : nullptr;
    if (widget && IsOwnedBy(widget, browser)) {
      owned.push_back(widget);
    }
  }
  return owned;
}

}  // namespace luzarix::window
