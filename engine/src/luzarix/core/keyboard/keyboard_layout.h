// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_KEYBOARD_KEYBOARD_LAYOUT_H_
#define LUZARIX_CORE_KEYBOARD_KEYBOARD_LAYOUT_H_

#include <array>
#include <cstddef>
#include <map>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace luzarix::core {

// The levels of a writing key: plain, with Shift, with AltGr, with both.
inline constexpr size_t kShiftLevel = 1;
inline constexpr size_t kAltGraphLevel = 2;
inline constexpr size_t kLevels = 4;

// One writing-system key of a layout: the physical key
// (KeyboardEvent.code), the virtual key Windows gives it, and the character
// it types on each level (0 for none).
struct LayoutKey {
  std::string code;
  int windows_key = 0;
  std::array<char16_t, kLevels> types = {};
  // The levels that are dead: the character is an accent for the next key.
  std::array<bool, kLevels> dead = {};
};

// What the accent of a dead key makes of the character after it.
struct Composition {
  char16_t accent = 0;
  char16_t base = 0;
  char16_t composed = 0;
};

// A layout of the device catalogue (`keyboard_keys` of the lbc/1 model).
struct KeyboardLayout {
  std::vector<LayoutKey> keys;
  std::vector<Composition> compositions;
  // navigator.keyboard.getLayoutMap(): value by code.
  std::map<std::string, std::string> shown;
};

// The key |code| of |layout|, or nullptr when it is no writing key there.
const LayoutKey* FindKey(const KeyboardLayout& layout, std::string_view code);

// The key that types |character| by itself, on its lowest level.
struct KeyForCharacter {
  std::string_view code;
  size_t level = 0;
};
std::optional<KeyForCharacter> FindCharacter(const KeyboardLayout& layout,
                                             char16_t character);

// What |accent| and |base| give together, 0 when nothing.
char16_t Compose(const KeyboardLayout& layout, char16_t accent, char16_t base);

// The right Alt key is AltGr: some key types a character with it.
bool UsesAltGraph(const KeyboardLayout& layout);

// The US layout: what a model without a known layout types with, and where
// characters the model's own layout lacks are typed.
const KeyboardLayout& AmericanLayout();

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_KEYBOARD_KEYBOARD_LAYOUT_H_
