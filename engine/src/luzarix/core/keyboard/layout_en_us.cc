// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

// The US English layout: writing-system keys of a 104/105-key keyboard.

#include "luzarix/core/keyboard/layout_tables.h"

namespace luzarix::core {

std::span<const KeyEntry> EnUsKeys() {
  static constexpr KeyEntry kKeys[] = {
    {"Backquote", "`", "~"},
    {"Digit1", "1", "!"},
    {"Digit2", "2", "@"},
    {"Digit3", "3", "#"},
    {"Digit4", "4", "$"},
    {"Digit5", "5", "%"},
    {"Digit6", "6", "^"},
    {"Digit7", "7", "&"},
    {"Digit8", "8", "*"},
    {"Digit9", "9", "("},
    {"Digit0", "0", ")"},
    {"Minus", "-", "_"},
    {"Equal", "=", "+"},
    {"KeyQ", "q", "Q"},
    {"KeyW", "w", "W"},
    {"KeyE", "e", "E"},
    {"KeyR", "r", "R"},
    {"KeyT", "t", "T"},
    {"KeyY", "y", "Y"},
    {"KeyU", "u", "U"},
    {"KeyI", "i", "I"},
    {"KeyO", "o", "O"},
    {"KeyP", "p", "P"},
    {"BracketLeft", "[", "{"},
    {"BracketRight", "]", "}"},
    {"Backslash", "\\", "|"},
    {"KeyA", "a", "A"},
    {"KeyS", "s", "S"},
    {"KeyD", "d", "D"},
    {"KeyF", "f", "F"},
    {"KeyG", "g", "G"},
    {"KeyH", "h", "H"},
    {"KeyJ", "j", "J"},
    {"KeyK", "k", "K"},
    {"KeyL", "l", "L"},
    {"Semicolon", ";", ":"},
    {"Quote", "'", "\""},
    {"KeyZ", "z", "Z"},
    {"KeyX", "x", "X"},
    {"KeyC", "c", "C"},
    {"KeyV", "v", "V"},
    {"KeyB", "b", "B"},
    {"KeyN", "n", "N"},
    {"KeyM", "m", "M"},
    {"Comma", ",", "<"},
    {"Period", ".", ">"},
    {"Slash", "/", "?"},
  };
  return kKeys;
}

}  // namespace luzarix::core
