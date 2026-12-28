// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_SHOWN_IN_PLACE_H_
#define LUZARIX_BROWSER_WINDOW_SHOWN_IN_PLACE_H_

#include "base/win/windows_types.h"

// A list, a menu, a question or a window of a page that a program opens while
// its user has something else in front. Windows shows what opens on top of all;
// here it opens right over the window it belongs to, under the others. UI
// thread.
namespace luzarix::window {

// Shows |window| like that, without activating it. False, and nothing done, for
// one that may open in front (TopWindows::OpensOver()).
bool ShowInPlace(HWND window);

// A minimised |window| is back on the desktop, and with it what was opened over
// it meanwhile, which nobody could see.
void RevealOver(HWND window);

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_SHOWN_IN_PLACE_H_
