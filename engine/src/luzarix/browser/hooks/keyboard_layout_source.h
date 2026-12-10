// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_KEYBOARD_LAYOUT_SOURCE_H_
#define LUZARIX_BROWSER_HOOKS_KEYBOARD_LAYOUT_SOURCE_H_

#include <optional>
#include <string>

#include "base/containers/flat_map.h"

namespace content {
class BrowserContext;
}

// navigator.keyboard.getLayoutMap() of a browser context's device model
// (row 22): content asks here with its context first and falls back to the
// host's real layout. No dependency on content.
namespace luzarix::hooks {

using KeyboardLayoutMap = base::flat_map<std::string, std::string>;
using KeyboardLayoutSource =
    std::optional<KeyboardLayoutMap> (*)(content::BrowserContext* context);

// Installed once by the browser component at start.
void SetKeyboardLayoutSource(KeyboardLayoutSource source);

std::optional<KeyboardLayoutMap> KeyboardLayoutMapFor(
    content::BrowserContext* context);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_KEYBOARD_LAYOUT_SOURCE_H_
