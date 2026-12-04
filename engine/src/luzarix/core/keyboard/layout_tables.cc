// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/keyboard/layout_tables.h"

#include <array>

namespace luzarix::core {

const KeyboardLayoutTable* FindLayout(std::string_view id) {
  static const std::array<KeyboardLayoutTable, 2> kLayouts = {{
      {"en-US", EnUsKeys()},
      {"ru-RU", RuRuKeys()},
  }};
  for (const KeyboardLayoutTable& layout : kLayouts) {
    if (layout.id == id) {
      return &layout;
    }
  }
  return nullptr;
}

std::optional<KeyEntry> LookupCode(const KeyboardLayoutTable& layout,
                                   std::string_view code) {
  for (const KeyEntry& entry : layout.keys) {
    if (entry.code == code) {
      return entry;
    }
  }
  return std::nullopt;
}

std::optional<KeyForCharacter> LookupCharacter(
    const KeyboardLayoutTable& layout, std::string_view character) {
  for (const KeyEntry& entry : layout.keys) {
    if (entry.key == character) {
      return KeyForCharacter{entry, false};
    }
  }
  for (const KeyEntry& entry : layout.keys) {
    if (entry.shift_key == character) {
      return KeyForCharacter{entry, true};
    }
  }
  return std::nullopt;
}

}  // namespace luzarix::core
