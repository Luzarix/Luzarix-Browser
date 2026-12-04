// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_KEYBOARD_LAYOUT_TABLES_H_
#define LUZARIX_CORE_KEYBOARD_LAYOUT_TABLES_H_

#include <optional>
#include <span>
#include <string_view>

namespace luzarix::core {

// One writing-system key of a layout: the physical key (KeyboardEvent.code)
// and the characters it types without and with Shift.
struct KeyEntry {
  std::string_view code;
  std::string_view key;
  std::string_view shift_key;
};

struct KeyboardLayoutTable {
  std::string_view id;  // "en-US", "ru-RU".
  std::span<const KeyEntry> keys;
};

// The layout with |id|, or nullptr when the core has no table for it.
const KeyboardLayoutTable* FindLayout(std::string_view id);

// The entry of |code| in |layout|.
std::optional<KeyEntry> LookupCode(const KeyboardLayoutTable& layout,
                                   std::string_view code);

// The key that types |character| in |layout| and whether Shift is needed.
struct KeyForCharacter {
  KeyEntry entry;
  bool shift;
};
std::optional<KeyForCharacter> LookupCharacter(
    const KeyboardLayoutTable& layout, std::string_view character);

// Tables of the layouts, one file each.
std::span<const KeyEntry> EnUsKeys();
std::span<const KeyEntry> RuRuKeys();

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_KEYBOARD_LAYOUT_TABLES_H_
