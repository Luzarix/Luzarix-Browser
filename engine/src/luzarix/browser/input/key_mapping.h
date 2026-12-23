// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_KEY_MAPPING_H_
#define LUZARIX_BROWSER_INPUT_KEY_MAPPING_H_

#include <optional>
#include <string_view>

#include "luzarix/core/keyboard/keyboard_layout.h"
#include "ui/events/keycodes/dom/dom_code.h"
#include "ui/events/keycodes/dom/dom_key.h"
#include "ui/events/keycodes/keyboard_codes.h"

namespace luzarix::input {

// A physical key as the platform reports it for the profile's layout.
struct MappedKey {
  ui::DomCode dom_code = ui::DomCode::NONE;
  // The Windows virtual key: the layout's own for a writing key.
  ui::KeyboardCode key_code = ui::VKEY_UNKNOWN;
  ui::DomKey dom_key = ui::DomKey::NONE;
  // The character the key types, 0 for none.
  char16_t character = 0;
  // The character is the accent of a dead key: it waits for the next one.
  bool dead = false;
  // The ui::EF_* modifiers the character needs (MapKeyValue).
  int flags = 0;
};

// The key |code| (KeyboardEvent.code) on |layout| with the modifiers |flags|
// (Shift and AltGr count): writing keys give what the layout has there, other
// keys (Enter, arrows, Escape) are as on every layout. Nothing for an unknown
// code.
std::optional<MappedKey> MapKey(std::string_view code,
                                const core::KeyboardLayout& layout,
                                int flags);

// The same key when it gives the character |value|: where |layout| has another
// one there, the person types on a second layout. Other values ("Dead") change
// nothing.
std::optional<MappedKey> MapKeyTyping(std::string_view code,
                                      std::string_view value,
                                      const core::KeyboardLayout& layout,
                                      int flags);

// The key that gives |value| (KeyboardEvent.key): a character by the layout,
// else by the US one, as a person switches to it; a named key ("Enter",
// "Shift", "AltGraph") where every keyboard has it. Nothing when no key gives
// it.
std::optional<MappedKey> MapKeyValue(std::string_view value,
                                     const core::KeyboardLayout& layout);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_KEY_MAPPING_H_
