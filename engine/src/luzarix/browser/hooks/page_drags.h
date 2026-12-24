// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_PAGE_DRAGS_H_
#define LUZARIX_BROWSER_HOOKS_PAGE_DRAGS_H_

#include <optional>

#include "ui/gfx/geometry/point.h"

namespace aura {
class Window;
}

namespace luzarix::hooks {

// What content asks when a page starts a drag, and while one lasts. The
// platform knows neither the button nor the pointer of the API's input. UI
// thread only.
struct PageDragSource {
  // Whether the pointer pressed in |root| is the API's: its drag runs inside
  // the engine.
  bool (*inside)(const aura::Window* root) = nullptr;
  // Where the API's pointer drags or has just dropped, in the screen.
  std::optional<gfx::Point> (*pointer)() = nullptr;
};

void SetPageDragSource(const PageDragSource& source);

bool DragsInside(const aura::Window* root);

// The pointer of the drag under way: the API's, else the platform's |cursor|.
gfx::Point DragPointer(const gfx::Point& cursor);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_PAGE_DRAGS_H_
