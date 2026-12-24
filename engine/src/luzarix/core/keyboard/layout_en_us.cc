// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

// The US English layout: writing-system keys of a 104/105-key keyboard.

#include "luzarix/core/keyboard/keyboard_layout.h"

namespace luzarix::core {

namespace {

struct AmericanKey {
  std::string_view code;
  int windows_key;
  char16_t plain;
  char16_t shifted;
};

constexpr AmericanKey kKeys[] = {
    {"Backquote", 0xC0, u'`', u'~'},    {"Digit1", 0x31, u'1', u'!'},
    {"Digit2", 0x32, u'2', u'@'},       {"Digit3", 0x33, u'3', u'#'},
    {"Digit4", 0x34, u'4', u'$'},       {"Digit5", 0x35, u'5', u'%'},
    {"Digit6", 0x36, u'6', u'^'},       {"Digit7", 0x37, u'7', u'&'},
    {"Digit8", 0x38, u'8', u'*'},       {"Digit9", 0x39, u'9', u'('},
    {"Digit0", 0x30, u'0', u')'},       {"Minus", 0xBD, u'-', u'_'},
    {"Equal", 0xBB, u'=', u'+'},        {"KeyQ", 0x51, u'q', u'Q'},
    {"KeyW", 0x57, u'w', u'W'},         {"KeyE", 0x45, u'e', u'E'},
    {"KeyR", 0x52, u'r', u'R'},         {"KeyT", 0x54, u't', u'T'},
    {"KeyY", 0x59, u'y', u'Y'},         {"KeyU", 0x55, u'u', u'U'},
    {"KeyI", 0x49, u'i', u'I'},         {"KeyO", 0x4F, u'o', u'O'},
    {"KeyP", 0x50, u'p', u'P'},         {"BracketLeft", 0xDB, u'[', u'{'},
    {"BracketRight", 0xDD, u']', u'}'}, {"Backslash", 0xDC, u'\\', u'|'},
    {"KeyA", 0x41, u'a', u'A'},         {"KeyS", 0x53, u's', u'S'},
    {"KeyD", 0x44, u'd', u'D'},         {"KeyF", 0x46, u'f', u'F'},
    {"KeyG", 0x47, u'g', u'G'},         {"KeyH", 0x48, u'h', u'H'},
    {"KeyJ", 0x4A, u'j', u'J'},         {"KeyK", 0x4B, u'k', u'K'},
    {"KeyL", 0x4C, u'l', u'L'},         {"Semicolon", 0xBA, u';', u':'},
    {"Quote", 0xDE, u'\'', u'"'},       {"IntlBackslash", 0xE2, u'\\', u'|'},
    {"KeyZ", 0x5A, u'z', u'Z'},         {"KeyX", 0x58, u'x', u'X'},
    {"KeyC", 0x43, u'c', u'C'},         {"KeyV", 0x56, u'v', u'V'},
    {"KeyB", 0x42, u'b', u'B'},         {"KeyN", 0x4E, u'n', u'N'},
    {"KeyM", 0x4D, u'm', u'M'},         {"Comma", 0xBC, u',', u'<'},
    {"Period", 0xBE, u'.', u'>'},       {"Slash", 0xBF, u'/', u'?'},
};

KeyboardLayout MakeAmericanLayout() {
  KeyboardLayout layout;
  for (const AmericanKey& key : kKeys) {
    LayoutKey entry;
    entry.code = key.code;
    entry.windows_key = key.windows_key;
    entry.types = {key.plain, key.shifted};
    layout.keys.push_back(entry);
    layout.shown.emplace(key.code,
                         std::string(1, static_cast<char>(key.plain)));
  }
  return layout;
}

}  // namespace

const KeyboardLayout& AmericanLayout() {
  static const KeyboardLayout& layout =
      *new KeyboardLayout(MakeAmericanLayout());
  return layout;
}

}  // namespace luzarix::core
