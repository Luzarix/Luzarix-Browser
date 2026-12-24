// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/popup_watch.h"

#include <utility>

#include "base/functional/bind.h"
#include "base/location.h"
#include "base/task/sequenced_task_runner.h"
#include "luzarix/browser/window/page_popups.h"

namespace luzarix::window {

PopupWatch::PopupWatch(aura::Window* page, base::RepeatingClosure changed)
    : page_(page), changed_(std::move(changed)) {
  if (aura::client::TransientWindowClient* client =
          aura::client::GetTransientWindowClient()) {
    transients_.Observe(client);
  }
  Follow(page);
  if (aura::Window* popup = PopupWindow(page)) {
    Follow(popup);
  }
  FollowBrowser();
}

PopupWatch::~PopupWatch() = default;

void PopupWatch::Follow(aura::Window* window) {
  if (!windows_.IsObservingSource(window)) {
    windows_.AddObservation(window);
  }
}

void PopupWatch::Follow(views::Widget* widget) {
  if (!widgets_.IsObservingSource(widget)) {
    widgets_.AddObservation(widget);
  }
}

void PopupWatch::FollowBrowser() {
  views::Widget* const browser =
      views::Widget::GetTopLevelWidgetForNativeView(page_);
  if (!browser) {
    return;
  }
  Follow(browser);
  for (views::Widget* window : OwnedWindows(browser)) {
    Follow(window);
  }
  for (views::Widget* panel :
       views::Widget::GetAllChildWidgets(browser->GetNativeView())) {
    Follow(panel);
  }
}

void PopupWatch::ChangedSoon() {
  base::SequencedTaskRunner::GetCurrentDefault()->PostTask(
      FROM_HERE, base::BindOnce(
                     [](base::WeakPtr<PopupWatch> watch) {
                       if (watch) {
                         watch->changed_.Run();
                       }
                     },
                     weak_factory_.GetWeakPtr()));
}

// The popup has neither a place nor a picture yet: OnWindowVisibilityChanged()
// follows.
void PopupWatch::OnTransientChildWindowAdded(aura::Window* parent,
                                             aura::Window* child) {
  if (parent == page_ && IsPopupWindow(child)) {
    Follow(child);
  }
}

void PopupWatch::OnTransientChildWindowRemoved(aura::Window* parent,
                                               aura::Window* child) {
  if (parent != page_ || !IsPopupWindow(child)) {
    return;
  }
  if (windows_.IsObservingSource(child)) {
    windows_.RemoveObservation(child);
  }
  changed_.Run();
}

// A page comes into a browser window when its tab is chosen.
void PopupWatch::OnWindowAddedToRootWindow(aura::Window* window) {
  if (window == page_) {
    FollowBrowser();
    changed_.Run();
  }
}

void PopupWatch::OnWindowRemovingFromRootWindow(aura::Window* window,
                                                aura::Window* new_root) {
  if (window == page_) {
    widgets_.RemoveAllObservations();
    ChangedSoon();
  }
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

// For the popup OnTransientChildWindowRemoved() comes next, or has come.
void PopupWatch::OnWindowDestroying(aura::Window* window) {
  windows_.RemoveObservation(window);
  if (window == page_) {
    // Nobody asks for the popups of a page that is gone.
    page_ = nullptr;
    widgets_.RemoveAllObservations();
    weak_factory_.InvalidateWeakPtrs();
  }
}

// It is not shown yet: OnWidgetVisibilityChanged() follows.
void PopupWatch::OnWidgetChildAdded(views::Widget* widget,
                                    views::Widget* child) {
  Follow(child);
}

void PopupWatch::OnWidgetVisibilityChanged(views::Widget* widget,
                                           bool visible) {
  changed_.Run();
}

void PopupWatch::OnWidgetBoundsChanged(views::Widget* widget,
                                       const gfx::Rect& new_bounds) {
  changed_.Run();
}

void PopupWatch::OnWidgetDestroying(views::Widget* widget) {
  widgets_.RemoveObservation(widget);
  ChangedSoon();
}

}  // namespace luzarix::window
