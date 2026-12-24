// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_POPUP_WATCH_H_
#define LUZARIX_BROWSER_WINDOW_POPUP_WATCH_H_

#include "base/functional/callback.h"
#include "base/memory/raw_ptr.h"
#include "base/memory/weak_ptr.h"
#include "base/scoped_multi_source_observation.h"
#include "base/scoped_observation.h"
#include "ui/aura/client/transient_window_client.h"
#include "ui/aura/client/transient_window_client_observer.h"
#include "ui/aura/window.h"
#include "ui/aura/window_observer.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/views/widget/widget.h"
#include "ui/views/widget/widget_observer.h"

namespace luzarix::window {

// Says when what OpenPopups() gives for one page may have changed: something
// opened, moved, changed its size or closed.
class PopupWatch : public aura::client::TransientWindowClientObserver,
                   public aura::WindowObserver,
                   public views::WidgetObserver {
 public:
  // |page|: the window of the page's view.
  PopupWatch(aura::Window* page, base::RepeatingClosure changed);
  PopupWatch(const PopupWatch&) = delete;
  PopupWatch& operator=(const PopupWatch&) = delete;
  ~PopupWatch() override;

 private:
  // aura::client::TransientWindowClientObserver:
  void OnTransientChildWindowAdded(aura::Window* parent,
                                   aura::Window* child) override;
  void OnTransientChildWindowRemoved(aura::Window* parent,
                                     aura::Window* child) override;
  // aura::WindowObserver:
  void OnWindowAddedToRootWindow(aura::Window* window) override;
  void OnWindowRemovingFromRootWindow(aura::Window* window,
                                      aura::Window* new_root) override;
  void OnWindowVisibilityChanged(aura::Window* window, bool visible) override;
  void OnWindowBoundsChanged(aura::Window* window,
                             const gfx::Rect& old_bounds,
                             const gfx::Rect& new_bounds,
                             ui::PropertyChangeReason reason) override;
  void OnWindowDestroying(aura::Window* window) override;
  // views::WidgetObserver:
  void OnWidgetChildAdded(views::Widget* widget, views::Widget* child) override;
  void OnWidgetVisibilityChanged(views::Widget* widget, bool visible) override;
  void OnWidgetBoundsChanged(views::Widget* widget,
                             const gfx::Rect& new_bounds) override;
  void OnWidgetDestroying(views::Widget* widget) override;

  void Follow(aura::Window* window);
  void Follow(views::Widget* widget);
  // The browser window the page is in now, with all it owns.
  void FollowBrowser();
  // Tells of it when the window that is going is gone.
  void ChangedSoon();

  raw_ptr<aura::Window> page_;
  const base::RepeatingClosure changed_;
  base::ScopedObservation<aura::client::TransientWindowClient,
                          aura::client::TransientWindowClientObserver>
      transients_{this};
  // The page's window and its popup's.
  base::ScopedMultiSourceObservation<aura::Window, aura::WindowObserver>
      windows_{this};
  base::ScopedMultiSourceObservation<views::Widget, views::WidgetObserver>
      widgets_{this};
  base::WeakPtrFactory<PopupWatch> weak_factory_{this};
};

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_POPUP_WATCH_H_
