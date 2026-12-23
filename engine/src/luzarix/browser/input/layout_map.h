// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_LAYOUT_MAP_H_
#define LUZARIX_BROWSER_INPUT_LAYOUT_MAP_H_

#include <string>

#include "base/containers/flat_map.h"
#include "luzarix/core/keyboard/keyboard_layout.h"

namespace luzarix::input {

// What navigator.keyboard.getLayoutMap() reports for |layout| (row 22): its
// writing-system keys as Chrome shows them. As Chrome does, a layout that
// cannot type ASCII (the Russian one) reports the Latin layout beside it
// instead (the US one, present on such systems).
base::flat_map<std::string, std::string> ModelLayoutMap(
    const core::KeyboardLayout& layout);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_LAYOUT_MAP_H_
