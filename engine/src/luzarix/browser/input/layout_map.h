// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_LAYOUT_MAP_H_
#define LUZARIX_BROWSER_INPUT_LAYOUT_MAP_H_

#include <string>
#include <string_view>

#include "base/containers/flat_map.h"

namespace luzarix::input {

// What navigator.keyboard.getLayoutMap() reports for |layout_id| (row 22):
// Chrome's writing-system keys with the characters of the layout tables the
// native input types with. As Chrome does, a layout that cannot type ASCII
// (ru-RU) reports the Latin layout instead (en-US, present on such systems).
base::flat_map<std::string, std::string> ModelLayoutMap(
    std::string_view layout_id);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_LAYOUT_MAP_H_
