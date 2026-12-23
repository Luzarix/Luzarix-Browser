// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_KEYBOARD_LAYOUT_JSON_H_
#define LUZARIX_BROWSER_MODEL_KEYBOARD_LAYOUT_JSON_H_

#include <optional>

#include "base/values.h"
#include "luzarix/core/keyboard/keyboard_layout.h"

namespace luzarix::model {

// Reads a keyboard layout of the device catalogue: `keys` (what
// getLayoutMap() says) and `typing` (what each key types, the dead keys and
// what they make). Nothing without a document or its keys.
std::optional<core::KeyboardLayout> ReadKeyboardLayout(
    const base::DictValue* document);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_KEYBOARD_LAYOUT_JSON_H_
