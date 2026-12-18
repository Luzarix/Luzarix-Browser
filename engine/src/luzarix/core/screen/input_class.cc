// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/screen/input_class.h"

namespace luzarix::core {

namespace {

// navigator.maxTouchPoints of Windows reports at most this many contacts
// (the lbp/1 limit as well).
constexpr int kMaxTouchPoints = 20;

}  // namespace

InputClass InputClassOf(int touch_points) {
  InputClass input;
  if (touch_points <= 0) {
    return input;
  }
  // Chrome on Windows (ui/base/pointer/pointer_device_win.cc): a touch screen
  // next to a mouse gives both pointers, hover from the mouse; the primary
  // pointer stays the fine one.
  input.max_touch_points =
      touch_points > kMaxTouchPoints ? kMaxTouchPoints : touch_points;
  input.pointer_types = kPointerCoarse | kPointerFine;
  return input;
}

}  // namespace luzarix::core
