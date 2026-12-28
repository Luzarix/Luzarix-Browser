// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_ATTENDED_WINDOW_H_
#define LUZARIX_BROWSER_WINDOW_ATTENDED_WINDOW_H_

#include <optional>

#include "base/win/windows_types.h"
#include "ui/gfx/geometry/rect.h"

// What a window on the desktop is to its pages while a program works in it
// (core/window/top_windows.h): in sight, at the place it has among the user's
// windows. UI thread.
namespace luzarix::window {

// Whether |window| is drawn and its pages are visible whatever hides it from
// the user: other windows, another virtual desktop, the taskbar, a locked
// screen.
void KeepInSight(HWND window, bool in_sight);

// On the screen, in pixels.
struct WindowPlace {
  gfx::Rect window;
  gfx::Rect client;
  bool maximised = false;
};

// Remembers where |window| is; a minimised one is nowhere.
void NotePlace(HWND window);

// Where a minimised |window| was that a program works in; nullopt for every
// other, whose place Windows tells.
std::optional<WindowPlace> PlaceKept(HWND window);

// The place of |window| for its pages.
WindowPlace PlaceOf(HWND window);

// Whether the message says that a person pressed a button, a finger or a key in
// the browser. The title bar and the keys that take one to another window do
// not count: whoever moves a window or leaves it does not work in it.
bool IsPersonsPress(UINT message, WPARAM w_param);

// Whether the message says only that the computer's mouse passes over a window
// in which a program has its own (TopWindows::ProgramPoints()).
bool IsPassingBy(HWND window, UINT message);

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_ATTENDED_WINDOW_H_
