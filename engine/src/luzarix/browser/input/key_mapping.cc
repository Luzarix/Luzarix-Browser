// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/key_mapping.h"

#include <string>

#include "base/containers/fixed_flat_map.h"
#include "base/strings/utf_string_conversions.h"
#include "luzarix/core/keyboard/layout_tables.h"
#include "ui/events/event_constants.h"
#include "ui/events/keycodes/dom/keycode_converter.h"
#include "ui/events/keycodes/keyboard_code_conversion.h"

namespace luzarix::input {

namespace {

constexpr char kUsLayout[] = "en-US";

// Keys whose value is not their code: the left one of each pair.
constexpr auto kCodeOfValue =
    base::MakeFixedFlatMap<std::string_view, std::string_view>({
        {" ", "Space"},
        {"Alt", "AltLeft"},
        {"Control", "ControlLeft"},
        {"Meta", "MetaLeft"},
        {"Shift", "ShiftLeft"},
    });

}  // namespace

std::optional<MappedKey> MapKey(std::string_view code,
                                std::string_view layout_id,
                                bool shift) {
  MappedKey key;
  key.dom_code = ui::KeycodeConverter::CodeStringToDomCode(code);
  if (key.dom_code == ui::DomCode::NONE ||
      !ui::DomCodeToUsLayoutDomKey(key.dom_code,
                                   shift ? ui::EF_SHIFT_DOWN : ui::EF_NONE,
                                   &key.dom_key, &key.key_code)) {
    return std::nullopt;
  }
  const core::KeyboardLayoutTable* layout = core::FindLayout(layout_id);
  const std::optional<core::KeyEntry> entry =
      layout ? core::LookupCode(*layout, code) : std::nullopt;
  if (entry) {
    const std::u16string typed =
        base::UTF8ToUTF16(shift ? entry->shift_key : entry->key);
    if (typed.size() == 1) {
      key.character = typed[0];
      key.dom_key = ui::DomKey::FromCharacter(typed[0]);
    }
  } else if (key.dom_key.IsCharacter()) {
    // Delete types nothing, though its key has a character.
    key.character = key.dom_key == ui::DomKey::DEL
                        ? 0
                        : static_cast<char16_t>(key.dom_key.ToCharacter());
  }
  return key;
}

std::optional<MappedKey> MapKeyValue(std::string_view value,
                                     std::string_view layout_id) {
  if (const auto code = kCodeOfValue.find(value); code != kCodeOfValue.end()) {
    return MapKey(code->second, layout_id, /*shift=*/false);
  }
  for (std::string_view id : {layout_id, std::string_view(kUsLayout)}) {
    const core::KeyboardLayoutTable* layout = core::FindLayout(id);
    const std::optional<core::KeyForCharacter> found =
        layout ? core::LookupCharacter(*layout, value) : std::nullopt;
    if (found) {
      std::optional<MappedKey> key =
          MapKey(found->entry.code, id, found->shift);
      if (key) {
        key->shift = found->shift;
      }
      return key;
    }
  }
  return MapKey(value, layout_id, /*shift=*/false);
}

}  // namespace luzarix::input
