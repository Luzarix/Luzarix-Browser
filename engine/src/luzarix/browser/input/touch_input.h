// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_TOUCH_INPUT_H_
#define LUZARIX_BROWSER_INPUT_TOUCH_INPUT_H_

#include <optional>

#include "ui/gfx/geometry/point_f.h"

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::input {

enum class TouchAction { kStart, kMove, kEnd, kCancel };

// How far a pen leans, in degrees.
struct PenTilt {
  double x = 0;
  double y = 0;
};

// One finger, or a pen when it has a tilt. |at| and |radius| are CSS pixels.
struct TouchContact {
  int id = 0;
  gfx::PointF at;
  float radius = 0;
  float force = 0;
  std::optional<PenTilt> tilt;
};

// A contact's event as the platform delivers it: the window's gestures (tap,
// scroll, pinch) come of the fingers' events, and a pen is a mouse that knows
// its pressure and tilt, as Chrome makes it of Windows Ink. |modifiers| are the
// held keys. False when the page has no window.
bool Touch(content::RenderWidgetHostView* view,
           TouchAction action,
           const TouchContact& contact,
           int modifiers);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_TOUCH_INPUT_H_
