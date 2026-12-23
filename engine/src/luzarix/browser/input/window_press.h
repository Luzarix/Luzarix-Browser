// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_WINDOW_PRESS_H_
#define LUZARIX_BROWSER_INPUT_WINDOW_PRESS_H_

#include "ui/gfx/geometry/point.h"

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::input {

// What a press at |at| of |page|'s view does to the windows in front of the
// page before it arrives (window::OpenPopups()): beside an open menu it closes
// the menu, and the window pressed becomes the active one, so a bubble that
// stays only while it is active closes. The platform does this for real input;
// an offscreen window has no part in the desktop's order of windows.
void PressWindows(content::RenderWidgetHostView* page, const gfx::Point& at);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_WINDOW_PRESS_H_
