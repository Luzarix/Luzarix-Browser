// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/layout_map.h"

#include <optional>

#include "luzarix/browser/input/key_mapping.h"
#include "ui/events/keycodes/dom/dom_keyboard_layout.h"
#include "ui/events/keycodes/dom/keycode_converter.h"

namespace luzarix::input {

namespace {

constexpr char kLatinLayout[] = "en-US";

}  // namespace

base::flat_map<std::string, std::string> ModelLayoutMap(
    std::string_view layout_id) {
  ui::DomKeyboardLayout layout;
  for (const ui::DomCode code : ui::kWritingSystemKeyDomCodes) {
    const std::optional<MappedKey> key = MapKey(
        ui::KeycodeConverter::DomCodeToCodeString(code), layout_id, false);
    if (key && key->character != 0) {
      layout.AddKeyMapping(code, key->character);
    }
  }
  if (!layout.IsAsciiCapable() && layout_id != kLatinLayout) {
    return ModelLayoutMap(kLatinLayout);
  }
  return layout.GetMap();
}

}  // namespace luzarix::input
