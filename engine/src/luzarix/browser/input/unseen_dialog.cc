// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/unseen_dialog.h"

#include <algorithm>
#include <cstdint>

#include "luzarix/browser/input/window_focus.h"
#include "luzarix/browser/window/window_activation.h"
#include "luzarix/browser/window/window_mode.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/views/widget/widget.h"

namespace luzarix::input {

namespace {

bool AnotherIsActive(const views::Widget& widget) {
  const core::window::Activation& windows = window::OffscreenActivation();
  const auto own = reinterpret_cast<window::WindowId>(
      widget.GetNativeWindow()->GetHost()->GetAcceleratedWidget());
  return std::ranges::any_of(windows.After(own), [&](window::WindowId other) {
    return windows.IsActive(other);
  });
}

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
  if (under_ && !under_->IsClosed() && !AnotherIsActive(*under_)) {
    ActivateWindow(under_.get());
  }
}

}  // namespace luzarix::input
