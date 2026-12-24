// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_NATIVE_INPUT_H_
#define LUZARIX_BROWSER_INPUT_NATIVE_INPUT_H_

#include <vector>

#include "base/files/file_path.h"
#include "ui/gfx/geometry/point_f.h"
#include "ui/gfx/geometry/vector2d.h"

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::input {

enum class MouseButton { kLeft, kMiddle, kRight, kBack, kForward };

// Input into a page's window as the platform delivers it (plan §8): mouse and
// wheel enter the window host's event sink, keys and text its input method,
// so the page sees trusted, complete sequences (pointer and mouse events,
// click counts, keydown / keypress / input / keyup, composition) and the
// browser's own handlers run. Points are CSS pixels of |view|; one over a
// window open in front of the page - its popup, a menu or a bubble of the
// browser - goes to that window (PointerRoute). |modifiers| are the held
// modifier keys (ui::EF_SHIFT_DOWN ...).
void MouseMove(content::RenderWidgetHostView* view,
               const gfx::PointF& at,
               int buttons_down,
               int modifiers = 0);
void MousePress(content::RenderWidgetHostView* view,
                const gfx::PointF& at,
                MouseButton button,
                int click_count,
                int modifiers = 0);
void MouseRelease(content::RenderWidgetHostView* view,
                  const gfx::PointF& at,
                  MouseButton button,
                  int click_count,
                  int modifiers = 0);
// The pointer comes to |at| with |files| from the desktop, its left button
// held: MouseMove() drags them on, MouseRelease() drops them. False while
// something else is dragged, or when the page has no window.
bool CarryFiles(content::RenderWidgetHostView* view,
                const gfx::PointF& at,
                const std::vector<base::FilePath>& files);
// |delta| as the page reads it (positive y scrolls down), in wheel units
// (120 per notch on Windows).
void Wheel(content::RenderWidgetHostView* view,
           const gfx::PointF& at,
           const gfx::Vector2d& delta,
           int modifiers = 0);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_NATIVE_INPUT_H_
