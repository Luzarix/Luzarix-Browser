// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/key_mapping.h"

#include <string>

#include "base/strings/utf_string_conversions.h"
#include "luzarix/core/keyboard/layout_tables.h"
#include "ui/events/event_constants.h"
#include "ui/events/keycodes/dom/keycode_converter.h"
#include "ui/events/keycodes/keyboard_code_conversion.h"

namespace luzarix::input {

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
    key.character = static_cast<char16_t>(key.dom_key.ToCharacter());
  }
  return key;
}

}  // namespace luzarix::input
