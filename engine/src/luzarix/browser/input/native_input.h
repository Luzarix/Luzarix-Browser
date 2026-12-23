// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_NATIVE_INPUT_H_
#define LUZARIX_BROWSER_INPUT_NATIVE_INPUT_H_

#include <string>
#include <string_view>

#include "luzarix/browser/input/key_mapping.h"
#include "ui/gfx/geometry/point.h"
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
// browser's own handlers run. Points are CSS pixels of |view|; |modifiers| are
// the held modifier keys (ui::EF_SHIFT_DOWN ...).
void MouseMove(content::RenderWidgetHostView* view,
               const gfx::Point& at,
               int buttons_down,
               int modifiers = 0);
void MousePress(content::RenderWidgetHostView* view,
                const gfx::Point& at,
                MouseButton button,
                int click_count,
                int modifiers = 0);
void MouseRelease(content::RenderWidgetHostView* view,
                  const gfx::Point& at,
                  MouseButton button,
                  int click_count,
                  int modifiers = 0);
// |delta| as the page reads it (positive y scrolls down), in wheel units
// (120 per notch on Windows).
void Wheel(content::RenderWidgetHostView* view,
           const gfx::Point& at,
           const gfx::Vector2d& delta,
           int modifiers = 0);

// One half of a key stroke; the press types the key's character when it has
// one and no shortcut is held. False when the page has no window.
bool KeyDown(content::RenderWidgetHostView* view,
             const MappedKey& key,
             int modifiers);
bool KeyUp(content::RenderWidgetHostView* view,
           const MappedKey& key,
           int modifiers);

// Press and release of the key |code| on |layout| with |modifiers|
// (ui::EF_SHIFT_DOWN ...), typing its character when it has one; false for
// an unknown code. Keys go to the active window, as the platform sends them:
// an open menu or popup of the page's window before the page itself.
bool PressKey(content::RenderWidgetHostView* view,
              std::string_view code,
              std::string_view layout,
              int modifiers);

// IME: the composition shown while typing, then the committed text.
void ComposeText(content::RenderWidgetHostView* view,
                 const std::u16string& text);
void CommitText(content::RenderWidgetHostView* view,
                const std::u16string& text);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_NATIVE_INPUT_H_
