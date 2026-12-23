// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/keyboard/keyboard_layout.h"

namespace luzarix::core {

const LayoutKey* FindKey(const KeyboardLayout& layout, std::string_view code) {
  for (const LayoutKey& key : layout.keys) {
    if (key.code == code) {
      return &key;
    }
  }
  return nullptr;
}

std::optional<KeyForCharacter> FindCharacter(const KeyboardLayout& layout,
                                             char16_t character) {
  if (character == 0) {
    return std::nullopt;
  }
  for (size_t level = 0; level < kLevels; ++level) {
    for (const LayoutKey& key : layout.keys) {
      if (key.types[level] == character && !key.dead[level]) {
        return KeyForCharacter{key.code, level};
      }
    }
  }
  return std::nullopt;
}

char16_t Compose(const KeyboardLayout& layout, char16_t accent, char16_t base) {
  for (const Composition& entry : layout.compositions) {
    if (entry.accent == accent && entry.base == base) {
      return entry.composed;
    }
  }
  return 0;
}

bool UsesAltGraph(const KeyboardLayout& layout) {
  for (const LayoutKey& key : layout.keys) {
    if (key.types[kAltGraphLevel] || key.types[kAltGraphLevel + kShiftLevel]) {
      return true;
    }
  }
  return false;
}

}  // namespace luzarix::core
