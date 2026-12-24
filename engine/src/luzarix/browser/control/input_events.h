// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_INPUT_EVENTS_H_
#define LUZARIX_BROWSER_CONTROL_INPUT_EVENTS_H_

#include <optional>
#include <string>
#include <string_view>

#include "base/values.h"
#include "luzarix/core/keyboard/keyboard_layout.h"

namespace content {
class WebContents;
}

namespace luzarix::control {

struct Pointer;

// Plays one input event of lba/1's shape — |kind| `mouse`, `key`, `wheel` or
// `text` — into |contents|'s window as native input; keys use |layout| (the
// model's keyboard layout). |pointer| is kept up to date: moves while a button
// is down are drags, a press or a wheel at another place moves the pointer
// there first. Returns what is wrong with the event, or nothing when it was
// played.
std::optional<std::string> PlayInputEvent(content::WebContents* contents,
                                          std::string_view kind,
                                          const base::DictValue& event,
                                          const core::KeyboardLayout& layout,
                                          Pointer& pointer);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_INPUT_EVENTS_H_
