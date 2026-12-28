// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include <windows.h>

#include <map>

#include "base/no_destructor.h"
#include "luzarix/browser/window/attended_window.h"
#include "luzarix/browser/window/window_activation.h"
#include "ui/aura/window_tree_host.h"

namespace luzarix::window {

namespace {

using Places = std::map<HWND, WindowPlace>;

Places& KnownPlaces() {
  static base::NoDestructor<Places> places;
  return *places;
}

WindowPlace Measured(HWND window) {
  WindowPlace place;
  RECT rect = {};
  ::GetWindowRect(window, &rect);
  place.window = gfx::Rect(rect);
  ::GetClientRect(window, &rect);
  POINT origin = {rect.left, rect.top};
  ::ClientToScreen(window, &origin);
  place.client = gfx::Rect(origin.x, origin.y, rect.right - rect.left,
                           rect.bottom - rect.top);
  place.maximised = ::IsZoomed(window);
  return place;
}

}  // namespace

void KeepInSight(HWND window, bool in_sight) {
  if (aura::WindowTreeHost* const host =
          aura::WindowTreeHost::GetForAcceleratedWidget(window)) {
    host->SetInSight(in_sight);
  }
}

void NotePlace(HWND window) {
  if (::IsIconic(window)) {
    return;
  }
  Places& places = KnownPlaces();
  const auto [known, is_new] =
      places.insert_or_assign(window, Measured(window));
  if (is_new) {
    std::erase_if(places,
                  [](const auto& entry) { return !::IsWindow(entry.first); });
  }
}

std::optional<WindowPlace> PlaceKept(HWND window) {
  if (!::IsIconic(window) ||
      !AllTopWindows().IsAttended(reinterpret_cast<WindowId>(window))) {
    return std::nullopt;
  }
  const Places& places = KnownPlaces();
  const auto found = places.find(window);
  return found == places.end() ? std::nullopt
                               : std::make_optional(found->second);
}

WindowPlace PlaceOf(HWND window) {
  return PlaceKept(window).value_or(Measured(window));
}

bool IsPersonsPress(UINT message, WPARAM w_param) {
  switch (message) {
    case WM_LBUTTONDOWN:
    case WM_LBUTTONDBLCLK:
    case WM_MBUTTONDOWN:
    case WM_MBUTTONDBLCLK:
    case WM_RBUTTONDOWN:
    case WM_RBUTTONDBLCLK:
    case WM_XBUTTONDOWN:
    case WM_XBUTTONDBLCLK:
    case WM_POINTERDOWN:
      return true;
    case WM_KEYDOWN:
      return w_param != VK_LWIN && w_param != VK_RWIN;
    default:
      return false;
  }
}

bool IsPassingBy(HWND window, UINT message) {
  switch (message) {
    case WM_MOUSEMOVE:
    case WM_MOUSELEAVE:
    case WM_NCMOUSEMOVE:
    case WM_NCMOUSELEAVE:
      return AllTopWindows().HasProgramsPointer(
          reinterpret_cast<WindowId>(window));
    default:
      return false;
  }
}

}  // namespace luzarix::window
