// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/key_mapping.h"

#include <array>
#include <string>

#include "base/containers/fixed_flat_map.h"
#include "base/strings/utf_string_conversions.h"
#include "ui/events/event_constants.h"
#include "ui/events/keycodes/dom/keycode_converter.h"
#include "ui/events/keycodes/keyboard_code_conversion.h"

namespace luzarix::input {

namespace {

// Keys whose value is not their code: the left one of each pair.
constexpr auto kCodeOfValue =
    base::MakeFixedFlatMap<std::string_view, std::string_view>({
        {" ", "Space"},
        {"Alt", "AltLeft"},
        {"AltGraph", "AltRight"},
        {"Control", "ControlLeft"},
        {"Meta", "MetaLeft"},
        {"Shift", "ShiftLeft"},
    });

size_t LevelOf(int flags) {
  return (flags & ui::EF_SHIFT_DOWN ? core::kShiftLevel : 0) +
         (flags & ui::EF_ALTGR_DOWN ? core::kAltGraphLevel : 0);
}

int FlagsOf(size_t level) {
  return (level & core::kShiftLevel ? ui::EF_SHIFT_DOWN : ui::EF_NONE) |
         (level & core::kAltGraphLevel ? ui::EF_ALTGR_DOWN : ui::EF_NONE);
}

// What the writing key |entry| gives on |level|. Where AltGr types nothing
// the key still has the value it has without it, as in Chrome.
void TakeCharacter(const core::LayoutKey& entry, size_t level, MappedKey& key) {
  key.key_code = static_cast<ui::KeyboardCode>(entry.windows_key);
  key.character = entry.types[level];
  key.dead = entry.dead[level];
  key.dom_key = ui::DomKey::UNIDENTIFIED;
  for (const size_t shown : {level, level & core::kShiftLevel, size_t{0}}) {
    if (const char16_t character = entry.types[shown]) {
      key.dom_key = entry.dead[shown]
                        ? ui::DomKey::DeadKeyFromCombiningCharacter(character)
                        : ui::DomKey::FromCharacter(character);
      return;
    }
  }
}

}  // namespace

std::optional<MappedKey> MapKey(std::string_view code,
                                const core::KeyboardLayout& layout,
                                int flags) {
  MappedKey key;
  key.dom_code = ui::KeycodeConverter::CodeStringToDomCode(code);
  if (key.dom_code == ui::DomCode::NONE) {
    return std::nullopt;
  }
  if (const core::LayoutKey* entry = core::FindKey(layout, code)) {
    TakeCharacter(*entry, LevelOf(flags), key);
    return key;
  }
  if (!ui::DomCodeToUsLayoutDomKey(key.dom_code, flags & ui::EF_SHIFT_DOWN,
                                   &key.dom_key, &key.key_code)) {
    return std::nullopt;
  }
  if (key.dom_code == ui::DomCode::ALT_RIGHT && core::UsesAltGraph(layout)) {
    key.dom_key = ui::DomKey::ALT_GRAPH;
  } else if (key.dom_key.IsCharacter() && key.dom_key != ui::DomKey::DEL) {
    // Delete types nothing, though its key has a character.
    key.character = static_cast<char16_t>(key.dom_key.ToCharacter());
  }
  return key;
}

std::optional<MappedKey> MapKeyTyping(std::string_view code,
                                      std::string_view value,
                                      const core::KeyboardLayout& layout,
                                      int flags) {
  const std::u16string text = base::UTF8ToUTF16(value);
  std::optional<MappedKey> key = MapKey(code, layout, flags);
  if (!key || text.size() != 1 || key->character == text[0]) {
    return key;
  }
  // The virtual keys of a second layout stand where the American ones do.
  key = MapKey(code, core::AmericanLayout(), flags);
  if (key) {
    key->character = text[0];
    key->dead = false;
    key->dom_key = ui::DomKey::FromCharacter(text[0]);
  }
  return key;
}

std::optional<MappedKey> MapKeyValue(std::string_view value,
                                     const core::KeyboardLayout& layout) {
  if (const auto code = kCodeOfValue.find(value); code != kCodeOfValue.end()) {
    return MapKey(code->second, layout, ui::EF_NONE);
  }
  const std::u16string text = base::UTF8ToUTF16(value);
  const std::array<const core::KeyboardLayout*, 2> layouts = {
      &layout, &core::AmericanLayout()};
  for (const core::KeyboardLayout* typed_on : layouts) {
    const std::optional<core::KeyForCharacter> found =
        text.size() == 1 ? core::FindCharacter(*typed_on, text[0])
                         : std::nullopt;
    if (found) {
      const int flags = FlagsOf(found->level);
      std::optional<MappedKey> key = MapKey(found->code, *typed_on, flags);
      if (key) {
        key->flags = flags;
      }
      return key;
    }
  }
  return MapKey(value, layout, ui::EF_NONE);
}

}  // namespace luzarix::input
