// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/page_popups.h"

#include <memory>
#include <utility>

#include "content/public/browser/render_widget_host.h"
#include "content/public/browser/render_widget_host_iterator.h"
#include "content/public/browser/render_widget_host_view.h"
#include "ui/aura/client/window_types.h"

namespace luzarix::window {

namespace {

bool IsPopup(const aura::Window* window) {
  return window->GetType() == aura::client::WINDOW_TYPE_MENU;
}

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

// The popup window of the page window |page|, shown or not yet.
aura::Window* PopupWindow(const aura::Window* page) {
  aura::client::TransientWindowClient* client =
      aura::client::GetTransientWindowClient();
  if (!client || !page) {
    return nullptr;
  }
  for (aura::Window* child : client->GetTransientChildren(page)) {
    if (IsPopup(child)) {
      return child;
    }
  }
  return nullptr;
}

}  // namespace

content::RenderWidgetHostView* OpenPopup(content::RenderWidgetHostView* view) {
  const aura::Window* popup =
      view ? PopupWindow(view->GetNativeView()) : nullptr;
  return popup && popup->IsVisible() ? ViewOf(popup) : nullptr;
}

const aura::Window* PageWindow(const aura::Window* window) {
  aura::client::TransientWindowClient* client =
      aura::client::GetTransientWindowClient();
  const aura::Window* parent =
      client && IsPopup(window) ? client->GetTransientParent(window) : nullptr;
  return parent ? parent : window;
}

PopupWatch::PopupWatch(aura::Window* page, base::RepeatingClosure changed)
    : page_(page), changed_(std::move(changed)) {
  if (aura::client::TransientWindowClient* client =
          aura::client::GetTransientWindowClient()) {
    transients_.Observe(client);
  }
  if (aura::Window* popup = PopupWindow(page)) {
    Follow(popup);
  }
}

PopupWatch::~PopupWatch() = default;

content::RenderWidgetHostView* PopupWatch::popup() const {
  return popup_ && popup_->IsVisible() ? ViewOf(popup_) : nullptr;
}

void PopupWatch::Follow(aura::Window* popup) {
  window_.Reset();
  popup_ = popup;
  window_.Observe(popup);
}

// The popup has neither a place nor a picture yet: OnWindowVisibilityChanged()
// follows.
void PopupWatch::OnTransientChildWindowAdded(aura::Window* parent,
                                             aura::Window* child) {
  if (parent == page_ && IsPopup(child)) {
    Follow(child);
  }
}

void PopupWatch::OnTransientChildWindowRemoved(aura::Window* parent,
                                               aura::Window* child) {
  if (parent != page_ || !IsPopup(child) || (popup_ && popup_ != child)) {
    return;
  }
  window_.Reset();
  popup_ = nullptr;
  changed_.Run();
}

void PopupWatch::OnWindowVisibilityChanged(aura::Window* window, bool visible) {
  changed_.Run();
}

void PopupWatch::OnWindowBoundsChanged(aura::Window* window,
                                       const gfx::Rect& old_bounds,
                                       const gfx::Rect& new_bounds,
                                       ui::PropertyChangeReason reason) {
  changed_.Run();
}

// OnTransientChildWindowRemoved() comes next, or has come.
void PopupWatch::OnWindowDestroying(aura::Window* window) {
  window_.Reset();
  popup_ = nullptr;
}

}  // namespace luzarix::window
