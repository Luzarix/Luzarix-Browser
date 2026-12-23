// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/keyboard_layout_json.h"

#include <algorithm>
#include <string>
#include <string_view>

#include "base/strings/utf_string_conversions.h"

namespace luzarix::model {

namespace {

// The one character of |text|, 0 for none.
char16_t CharacterOf(std::string_view text) {
  const std::u16string wide = base::UTF8ToUTF16(text);
  return wide.size() == 1 ? wide[0] : 0;
}

// One entry of `typing.keys`: {"vk", "types", "dead"}.
core::LayoutKey ReadKey(const std::string& code, const base::DictValue& from) {
  core::LayoutKey key;
  key.code = code;
  key.windows_key = from.FindInt("vk").value_or(0);
  if (const base::ListValue* types = from.FindList("types")) {
    const size_t levels = std::min(types->size(), core::kLevels);
    for (size_t level = 0; level < levels; ++level) {
      const std::string* text = (*types)[level].GetIfString();
      key.types[level] = text ? CharacterOf(*text) : 0;
    }
  }
  if (const base::ListValue* dead = from.FindList("dead")) {
    for (const base::Value& level : *dead) {
      const size_t index = static_cast<size_t>(level.GetIfInt().value_or(-1));
      if (index < core::kLevels) {
        key.dead[index] = true;
      }
    }
  }
  return key;
}

// `typing.dead`: accent -> the character after it -> what both give.
void ReadCompositions(const base::DictValue& dead, core::KeyboardLayout& out) {
  for (const auto [accent, made] : dead) {
    if (!made.is_dict()) {
      continue;
    }
    for (const auto [base, composed] : made.GetDict()) {
      if (const std::string* text = composed.GetIfString()) {
        out.compositions.push_back(
            {CharacterOf(accent), CharacterOf(base), CharacterOf(*text)});
      }
    }
  }
}

}  // namespace

std::optional<core::KeyboardLayout> ReadKeyboardLayout(
    const base::DictValue* document) {
  const base::DictValue* keys =
      document ? document->FindDictByDottedPath("typing.keys") : nullptr;
  if (!keys || keys->empty()) {
    return std::nullopt;
  }
  core::KeyboardLayout layout;
  for (const auto [code, key] : *keys) {
    if (key.is_dict()) {
      layout.keys.push_back(ReadKey(code, key.GetDict()));
    }
  }
  if (const base::DictValue* dead =
          document->FindDictByDottedPath("typing.dead")) {
    ReadCompositions(*dead, layout);
  }
  if (const base::DictValue* shown = document->FindDict("keys")) {
    for (const auto [code, value] : *shown) {
      if (const std::string* text = value.GetIfString()) {
        layout.shown.emplace(code, *text);
      }
    }
  }
  return layout;
}

}  // namespace luzarix::model
