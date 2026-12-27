// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_INPUT_SCHEDULE_H_
#define LUZARIX_BROWSER_CONTROL_INPUT_SCHEDULE_H_

#include "base/memory/scoped_refptr.h"
#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"
#include "luzarix/core/keyboard/keyboard_layout.h"

namespace content {
class WebContents;
}

namespace luzarix::control {

struct Pointer;

// Why input for a page did not reach it.
inline constexpr char kNothingDrawn[] = "the page has drawn nothing yet";

// Every item has a non-decreasing `at_ms` and an `event` with a `kind`.
bool ScheduleIsValid(const base::ListValue& events);

// `input.schedule`: plays the valid |events| into |page|, each at its time.
void PlaySchedule(content::WebContents& page,
                  base::ListValue events,
                  const core::KeyboardLayout& layout,
                  scoped_refptr<Pointer> pointer,
                  RpcReplyCallback reply,
                  RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_INPUT_SCHEDULE_H_
