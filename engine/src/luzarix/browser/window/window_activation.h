// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_WINDOW_ACTIVATION_H_
#define LUZARIX_BROWSER_WINDOW_WINDOW_ACTIVATION_H_

#include "luzarix/core/window/top_windows.h"

namespace luzarix::window {

using core::window::TopWindow;
using core::window::WindowId;

// The top windows of this host and which of them are active, offscreen and on
// the desktop. The hook in ui/views keeps them. UI thread.
core::window::TopWindows& AllTopWindows();

// |window| belongs to |owner|, which Windows is not told: the list of a
// <select> and other popups of a page.
void NoteOwner(WindowId window, WindowId owner);

// A window was hidden: the next one gets active, but not at once. The caller
// may still need the window, and others learn of it.
void LeaveWhenHidden(WindowId window);

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_WINDOW_ACTIVATION_H_
