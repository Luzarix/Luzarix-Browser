// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/unseen_dialog.h"

#include "luzarix/browser/input/window_focus.h"
#include "luzarix/browser/window/window_mode.h"
#include "ui/views/widget/widget.h"

namespace luzarix::input {

UnseenDialog::UnseenDialog(gfx::NativeWindow owner) {
  if (!owner || !window::IsOffscreen()) {
    return;
  }
  views::Widget* const widget =
      views::Widget::GetTopLevelWidgetForNativeView(owner);
  if (widget && IsWindowActive(widget)) {
    widget->Deactivate();
    under_ = widget->GetWeakPtr();
  }
}

UnseenDialog::~UnseenDialog() {
  if (under_ && !under_->IsClosed()) {
    ActivateWindow(under_.get());
  }
}

}  // namespace luzarix::input
