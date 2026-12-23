// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_POINTER_ROUTE_H_
#define LUZARIX_BROWSER_INPUT_POINTER_ROUTE_H_

#include <optional>

#include "base/memory/raw_ptr.h"
#include "ui/aura/window_tracker.h"
#include "ui/gfx/geometry/point.h"

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::input {

// A view and a point in it.
struct PointerTarget {
  raw_ptr<content::RenderWidgetHostView> view;
  gfx::Point at;
};

// Where a pointer at |at| of |page| is: over the popup the page has open, or
// over the page.
PointerTarget TargetAt(content::RenderWidgetHostView* page, gfx::Point at);

// Which window a pointer reaches: that of the page, or that of the popup the
// page has open (a list, a picker) where the popup lies over it. A press holds
// the pointer: until the release it stays with the window it pressed, as the
// platform's own capture does. Points are given in the page's view.
class PointerRoute {
 public:
  PointerRoute();
  PointerRoute(const PointerRoute&) = delete;
  PointerRoute& operator=(const PointerRoute&) = delete;
  ~PointerRoute();

  PointerTarget Press(content::RenderWidgetHostView* page, gfx::Point at);
  // |held|: a button is down, a finger is on the screen.
  PointerTarget Move(content::RenderWidgetHostView* page,
                     gfx::Point at,
                     bool held);
  PointerTarget Release(content::RenderWidgetHostView* page, gfx::Point at);

  // The pointer went to |target|: the window it left with that, which the
  // platform tells so, with the pointer's place in it.
  std::optional<PointerTarget> Leave(content::RenderWidgetHostView* page,
                                     gfx::Point at,
                                     const PointerTarget& target);

 private:
  // The window pressed and the one the pointer is over, while they exist.
  aura::WindowTracker pressed_;
  aura::WindowTracker over_;
};

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_POINTER_ROUTE_H_
