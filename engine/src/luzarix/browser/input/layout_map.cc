// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/layout_map.h"

namespace luzarix::input {

namespace {

// ui::DomKeyboardLayout::IsAsciiCapable(): the A key types a Latin letter.
bool TypesAscii(const core::KeyboardLayout& layout) {
  const auto found = layout.shown.find("KeyA");
  return found != layout.shown.end() && found->second.size() == 1 &&
         found->second[0] >= 'a' && found->second[0] <= 'z';
}

}  // namespace

base::flat_map<std::string, std::string> ModelLayoutMap(
    const core::KeyboardLayout& layout) {
  const core::KeyboardLayout& reported =
      TypesAscii(layout) ? layout : core::AmericanLayout();
  return {reported.shown.begin(), reported.shown.end()};
}

}  // namespace luzarix::input
