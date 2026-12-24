// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_WINDOW_ACTIVATION_H_
#define LUZARIX_BROWSER_WINDOW_WINDOW_ACTIVATION_H_

#include "base/functional/callback_forward.h"
#include "luzarix/core/window/activation.h"

namespace luzarix::window {

using core::window::WindowId;

// Which offscreen window is active: Windows gives the activation to shown
// windows only. The hook in ui/views keeps it; nothing here touches the focus
// of the real desktop. UI thread.
core::window::Activation& OffscreenActivation();

// Tells the desktop of a native window; 0 for a window it does not know.
using DesktopFinder = base::RepeatingCallback<WindowId(WindowId)>;

// Each profile has a desktop of its own: a window of one never takes the focus
// from a page of another. A null finder forgets the last one.
void SetDesktopFinder(DesktopFinder finder);

// What the finder says of |native_window|; 0 without one.
WindowId KnownDesktop(WindowId native_window);

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_WINDOW_ACTIVATION_H_
