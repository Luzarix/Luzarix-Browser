// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_SCREEN_INPUT_CLASS_H_
#define LUZARIX_CORE_SCREEN_INPUT_CLASS_H_

namespace luzarix::core {

// Bits of the `any-pointer` / `any-hover` media features, the values of
// Chromium's ui::PointerType and ui::HoverType.
inline constexpr int kPointerNone = 1 << 0;
inline constexpr int kPointerCoarse = 1 << 1;
inline constexpr int kPointerFine = 1 << 2;
inline constexpr int kHoverNone = 1 << 0;
inline constexpr int kHoverHover = 1 << 1;

// What a page learns of the input devices (row 23): navigator.maxTouchPoints
// and the pointer / hover media features.
struct InputClass {
  int max_touch_points = 0;
  // Bitmasks of the pointer and hover kinds present (`any-pointer`,
  // `any-hover`).
  int pointer_types = kPointerFine;
  int hover_types = kHoverHover;
  // The primary pointer and hover kind (`pointer`, `hover`): one bit each.
  int primary_pointer = kPointerFine;
  int primary_hover = kHoverHover;
};

// The input class of a desktop computer with |touch_points| touch points, as
// Chrome reports it on Windows and macOS: every model is a computer with a
// mouse or touchpad, so the primary pointer is fine and hovers; a touch screen
// adds the coarse pointer (a Windows laptop with a touch screen).
InputClass InputClassOf(int touch_points);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_SCREEN_INPUT_CLASS_H_
