// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_DEV_INPUT_STEPS_H_
#define LUZARIX_BROWSER_DEV_INPUT_STEPS_H_

#include "base/values.h"

namespace luzarix::dev {

// Runs one input step of the development driver on the shown page; false when
// |step| is not an input step. Points are CSS pixels of the page:
//
//   {"click": [x, y], "button": "left" | "middle" | "right", "clicks": 1}
//   {"mouse": "move" | "down" | "up", "at": [x, y], "button": ..., "clicks": 1}
//   {"wheel": [dx, dy], "at": [x, y]}           wheel units, 120 per notch
//   {"key": "KeyQ", "layout": "ru-RU", "shift": false, "ctrl": false}
//   {"compose": "ni"}  {"commit": "..."}        IME composition, committed text
bool RunInputStep(const base::DictValue& step);

}  // namespace luzarix::dev

#endif  // LUZARIX_BROWSER_DEV_INPUT_STEPS_H_
