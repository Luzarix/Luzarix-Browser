// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_KEY_INPUT_H_
#define LUZARIX_BROWSER_INPUT_KEY_INPUT_H_

#include <string_view>

#include "luzarix/browser/input/ime_input.h"
#include "luzarix/browser/input/key_mapping.h"

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::input {

// One half of a key stroke on |layout|; the press types the key's character
// when it has one and no shortcut is held, a dead key's together with the
// next. AltGr comes with the left Control Windows presses before it. False
// when the page has no window.
//
// A key pressed or released while the page has a composition, or taken by the
// input method (|ime|), first comes as "Process", as ui::TSFTextStore sends
// it; one the method keeps (|kept| at its release) comes as nothing else.
bool KeyDown(content::RenderWidgetHostView* view,
             const MappedKey& key,
             int modifiers,
             const core::KeyboardLayout& layout,
             const ImeStep* ime = nullptr);
bool KeyUp(content::RenderWidgetHostView* view,
           const MappedKey& key,
           int modifiers,
           bool kept = false);

// Press and release of the key |code| on |layout| with |modifiers|
// (ui::EF_SHIFT_DOWN ...), typing its character when it has one; false for
// an unknown code. Keys go to the active window, as the platform sends them:
// an open menu or popup of the page's window before the page itself.
bool PressKey(content::RenderWidgetHostView* view,
              std::string_view code,
              const core::KeyboardLayout& layout,
              int modifiers);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_KEY_INPUT_H_
