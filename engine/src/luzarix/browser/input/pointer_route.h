// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_POINTER_ROUTE_H_
#define LUZARIX_BROWSER_INPUT_POINTER_ROUTE_H_

#include <optional>

#include "base/memory/raw_ptr.h"
#include "ui/aura/window_tracker.h"
#include "ui/gfx/geometry/point_f.h"

namespace aura {
class Window;
}

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::input {

// The root of a platform window - that of the page or one in front of it - and
// a point in it, in DIPs; no root when the page is in no window.
struct PointerTarget {
  raw_ptr<aura::Window> root;
  gfx::PointF at;
};

enum class PointerKind { kMouse, kFinger };

// Where a pointer at |at| of |page| is: over the topmost window open in front
// of the page (window::OpenPopups()), or over the page. An open menu takes all
// events of the mouse, wherever it is, and finds its submenus itself.
PointerTarget TargetAt(content::RenderWidgetHostView* page,
                       gfx::PointF at,
                       PointerKind kind);

// Which window a pointer reaches as it moves. A press holds the pointer: until
// the release it stays with the window it pressed, as the platform's own
// capture does. Points are given in the page's view.
class PointerRoute {
 public:
  explicit PointerRoute(PointerKind kind);
  PointerRoute(const PointerRoute&) = delete;
  PointerRoute& operator=(const PointerRoute&) = delete;
  ~PointerRoute();

  PointerTarget Press(content::RenderWidgetHostView* page, gfx::PointF at);
  // |held|: a button is down, a finger is on the screen.
  PointerTarget Move(content::RenderWidgetHostView* page,
                     gfx::PointF at,
                     bool held);
  PointerTarget Release(content::RenderWidgetHostView* page, gfx::PointF at);

  // The pointer went to |target|: the window it left with that, which the
  // platform tells so, with the pointer's place in it.
  std::optional<PointerTarget> Leave(content::RenderWidgetHostView* page,
                                     gfx::PointF at,
                                     const PointerTarget& target);

 private:
  const PointerKind kind_;
  // The window pressed and the one the pointer is over, while they exist.
  aura::WindowTracker pressed_;
  aura::WindowTracker over_;
};

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_POINTER_ROUTE_H_
