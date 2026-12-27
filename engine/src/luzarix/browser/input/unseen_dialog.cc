// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/unseen_dialog.h"

#include "base/rand_util.h"
#include "luzarix/browser/input/window_focus.h"
#include "luzarix/browser/window/window_mode.h"
#include "ui/views/widget/widget.h"

namespace luzarix::input {

namespace {

constexpr base::TimeDelta kShortestLook = base::Milliseconds(1400);
constexpr base::TimeDelta kLongestLook = base::Milliseconds(4200);

}  // namespace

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

// static
base::TimeDelta UnseenDialog::TimeToClose() {
  return base::RandTimeDelta(kShortestLook, kLongestLook);
}

}  // namespace luzarix::input
