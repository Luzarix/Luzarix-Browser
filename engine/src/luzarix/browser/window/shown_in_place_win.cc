// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include <dwmapi.h>
#include <windows.h>

#include <map>

#include "base/no_destructor.h"
#include "luzarix/browser/window/shown_in_place.h"
#include "luzarix/browser/window/window_activation.h"

namespace luzarix::window {

namespace {

constexpr UINT kOnlyOrder = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE;

WindowId IdOf(HWND window) {
  return reinterpret_cast<WindowId>(window);
}

// The windows nobody can see, and the minimised one each was opened over.
std::map<HWND, HWND>& Unseen() {
  static base::NoDestructor<std::map<HWND, HWND>> unseen;
  return *unseen;
}

void Cloak(HWND window, BOOL cloaked) {
  ::DwmSetWindowAttribute(window, DWMWA_CLOAK, &cloaked, sizeof(cloaked));
}

bool IsTopmost(HWND window) {
  return ::GetWindowLongPtr(window, GWL_EXSTYLE) & WS_EX_TOPMOST;
}

// Whether the computer's user has a window of the same profile in front.
bool IsInFront(HWND window) {
  const HWND front = ::GetForegroundWindow();
  return front && AllTopWindows().AreOfOneDesktop(IdOf(front), IdOf(window));
}

// A browser window has a button of its own in the taskbar; a list, a menu and a
// question have not.
bool IsPopup(HWND window) {
  return ::GetWindow(window, GW_OWNER) ||
         ::GetWindowLongPtr(window, GWL_STYLE) & WS_POPUP;
}

// The window after which one opened over |under| comes: the lowest of those
// above it that do not belong to the same browser window.
HWND PlaceOver(HWND window, HWND under) {
  HWND above = ::GetWindow(under, GW_HWNDPREV);
  while (above && (above == window ||
                   AllTopWindows().OpensOver(IdOf(above)) == IdOf(under))) {
    above = ::GetWindow(above, GW_HWNDPREV);
  }
  if (above && !IsTopmost(above)) {
    return above;
  }
  return IsTopmost(window) ? HWND_NOTOPMOST : HWND_TOP;
}

}  // namespace

StaysInPlace::StaysInPlace(HWND window) {
  if (!::IsWindowVisible(window) || !AllTopWindows().IsAttended(IdOf(window)) ||
      IsInFront(window)) {
    return;
  }
  window_ = window;
  after_ = ::IsIconic(window) ? HWND_BOTTOM : PlaceOver(window, window);
  Cloak(window, TRUE);
}

StaysInPlace::~StaysInPlace() {
  if (window_ && ::IsWindow(window_)) {
    ::SetWindowPos(window_, after_, 0, 0, 0, 0, kOnlyOrder | SWP_NOOWNERZORDER);
    Cloak(window_, FALSE);
  }
}

void ComeBackUnseen(HWND window) {
  if (::IsIconic(window) && AllTopWindows().IsAttended(IdOf(window))) {
    const StaysInPlace stays(window);
    ::ShowWindow(window, SW_SHOWNOACTIVATE);
  }
}

bool ShowInPlace(HWND window) {
  const HWND under =
      reinterpret_cast<HWND>(AllTopWindows().OpensOver(IdOf(window)));
  if (!under || IsInFront(under)) {
    return false;
  }
  HWND after = nullptr;
  if (!::IsIconic(under)) {
    after = PlaceOver(window, under);
  } else if (IsPopup(window)) {
    Cloak(window, TRUE);
    Unseen().insert_or_assign(window, under);
    after = HWND_TOP;
  } else {
    after = HWND_BOTTOM;
  }
  ::SetWindowPos(window, after, 0, 0, 0, 0,
                 kOnlyOrder | SWP_NOOWNERZORDER | SWP_SHOWWINDOW);
  return true;
}

void RevealOver(HWND window) {
  std::erase_if(Unseen(), [window](const auto& entry) {
    const auto [opened, under] = entry;
    if (under == window && ::IsWindow(opened)) {
      Cloak(opened, FALSE);
    }
    return under == window || !::IsWindow(opened);
  });
}

}  // namespace luzarix::window
