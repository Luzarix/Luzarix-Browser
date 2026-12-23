// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_KEY_MAPPING_H_
#define LUZARIX_BROWSER_INPUT_KEY_MAPPING_H_

#include <optional>
#include <string_view>

#include "ui/events/keycodes/dom/dom_code.h"
#include "ui/events/keycodes/dom/dom_key.h"
#include "ui/events/keycodes/keyboard_codes.h"

namespace luzarix::input {

// A physical key as the platform reports it for the profile's layout.
struct MappedKey {
  ui::DomCode dom_code = ui::DomCode::NONE;
  // Windows virtual keys follow the physical key, whatever the layout.
  ui::KeyboardCode key_code = ui::VKEY_UNKNOWN;
  ui::DomKey dom_key = ui::DomKey::NONE;
  // The character the key types, 0 for none.
  char16_t character = 0;
  // Shift is needed to type it (MapKeyValue).
  bool shift = false;
};

// The key |code| (KeyboardEvent.code) typed on |layout_id| ("en-US",
// "ru-RU") with Shift as |shift|: writing keys take their key and character
// from the profile's layout table, other keys (Enter, arrows, Escape) are as
// on every layout. Nothing for an unknown code.
std::optional<MappedKey> MapKey(std::string_view code,
                                std::string_view layout_id,
                                bool shift);

// The key that gives |value| (KeyboardEvent.key): a character by the layout,
// else by the US one, as a person switches to it; a named key ("Enter",
// "Shift") where every keyboard has it. Nothing when no key gives it.
std::optional<MappedKey> MapKeyValue(std::string_view value,
                                     std::string_view layout_id);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_KEY_MAPPING_H_
