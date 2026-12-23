// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_PAGE_POPUPS_H_
#define LUZARIX_BROWSER_WINDOW_PAGE_POPUPS_H_

#include "base/functional/callback.h"
#include "base/memory/raw_ptr.h"
#include "base/scoped_observation.h"
#include "ui/aura/client/transient_window_client.h"
#include "ui/aura/client/transient_window_client_observer.h"
#include "ui/aura/window.h"
#include "ui/aura/window_observer.h"

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::window {

// A page's popup - the list of a <select>, a date or colour picker, a data
// list - is a window of its own in front of the page: pictures of the page do
// not hold it, and a pointer sent to the page does not reach it.

// The popup the page of |view| has open; null for none.
content::RenderWidgetHostView* OpenPopup(content::RenderWidgetHostView* view);

// The window of the page whose popup |window| is; else |window| itself.
const aura::Window* PageWindow(const aura::Window* window);

// Says when the popup of one page opens, moves, changes its size or closes.
class PopupWatch : public aura::client::TransientWindowClientObserver,
                   public aura::WindowObserver {
 public:
  // |page|: the window of the page's view.
  PopupWatch(aura::Window* page, base::RepeatingClosure changed);
  PopupWatch(const PopupWatch&) = delete;
  PopupWatch& operator=(const PopupWatch&) = delete;
  ~PopupWatch() override;

  // The open popup; null for none.
  content::RenderWidgetHostView* popup() const;

 private:
  // aura::client::TransientWindowClientObserver:
  void OnTransientChildWindowAdded(aura::Window* parent,
                                   aura::Window* child) override;
  void OnTransientChildWindowRemoved(aura::Window* parent,
                                     aura::Window* child) override;
  // aura::WindowObserver:
  void OnWindowVisibilityChanged(aura::Window* window, bool visible) override;
  void OnWindowBoundsChanged(aura::Window* window,
                             const gfx::Rect& old_bounds,
                             const gfx::Rect& new_bounds,
                             ui::PropertyChangeReason reason) override;
  void OnWindowDestroying(aura::Window* window) override;

  void Follow(aura::Window* popup);

  // Compared only: the page may be gone before its watch.
  const raw_ptr<const aura::Window, DanglingUntriaged> page_;
  const base::RepeatingClosure changed_;
  raw_ptr<aura::Window> popup_ = nullptr;
  base::ScopedObservation<aura::client::TransientWindowClient,
                          aura::client::TransientWindowClientObserver>
      transients_{this};
  base::ScopedObservation<aura::Window, aura::WindowObserver> window_{this};
};

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_PAGE_POPUPS_H_
