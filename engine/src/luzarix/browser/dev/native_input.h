// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_DEV_NATIVE_INPUT_H_
#define LUZARIX_BROWSER_DEV_NATIVE_INPUT_H_

#include <string>

#include "base/values.h"

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::dev {

// The view of the shown page: the main widget of a visible tab (null: none).
content::RenderWidgetHostView* ShownPageView();

// A click at |at| (CSS pixels of the shown page) through the window host's
// event sink, as native input arrives: move, press, release.
void ClickPage(const base::ListValue& at, bool right);

// "Escape", "Enter" or "Down" to the newest shown window (a popup, else the
// browser).
void PressKey(const std::string& name);

}  // namespace luzarix::dev

#endif  // LUZARIX_BROWSER_DEV_NATIVE_INPUT_H_
