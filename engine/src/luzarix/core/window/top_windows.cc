// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/window/top_windows.h"

#include <algorithm>

namespace luzarix::core::window {

TopWindows::TopWindows(bool shown, Lookup owner_of)
    : shown_(shown), ownership_(owner_of) {}

TopWindows::~TopWindows() = default;

void TopWindows::SetDesktopFinder(Lookup finder) {
  ownership_.SetDesktopFinder(finder);
}

void TopWindows::Add(TopWindow& window) {
  const WindowId handle = window.Handle();
  if (!windows_.emplace(handle, &window).second) {
    return;
  }
  activation_.Add(handle, ownership_.DesktopOf(handle));
  if (shown_ && IsAttended(handle)) {
    window.TellAttended(true);
  }
}

void TopWindows::Remove(const TopWindow& window) {
  // Its handle may be gone already.
  const auto found = std::ranges::find_if(
      windows_,
      [&window](const auto& entry) { return entry.second == &window; });
  if (found != windows_.end()) {
    const WindowId handle = found->first;
    activation_.Remove(handle);
    closing_.erase(handle);
    // A window without a profile was a desktop by itself.
    with_person_.erase(handle);
    with_programs_pointer_.erase(handle);
    windows_.erase(found);
  }
}

void TopWindows::Close(TopWindow& window) {
  const WindowId handle = window.Handle();
  if (Find(handle)) {
    closing_.insert(handle);
    if (IsAttended(handle)) {
      Deactivate(window);
    }
  }
}

void TopWindows::LeaveIfHidden(WindowId handle) {
  TopWindow* const window = Find(handle);
  if (window && !window->MayBeActive() && IsAttended(handle)) {
    Deactivate(*window);
  }
}

void TopWindows::Activate(TopWindow& window) {
  const WindowId handle = window.Handle();
  Add(window);
  if (IsActive(handle)) {
    return;
  }
  // As on a desktop, the one that was active learns of it first - and may
  // change it again.
  const WindowId before =
      activation_.Enter(handle, ownership_.DesktopOf(handle));
  if (TopWindow* const other = Find(before)) {
    other->TellActive(false);
  }
  if (IsActive(handle)) {
    window.TellActive(true);
  }
}

void TopWindows::Deactivate(TopWindow& window) {
  const WindowId handle = window.Handle();
  if (!IsActive(handle)) {
    return;
  }
  if (TopWindow* const next = Find(NextAfter(handle))) {
    Activate(*next);
    return;
  }
  activation_.Leave(handle);
  window.TellActive(false);
}

bool TopWindows::IsActive(WindowId handle) const {
  return activation_.IsActive(handle);
}

bool TopWindows::HasActive(WindowId handle) const {
  return std::ranges::any_of(WindowsOn(ownership_.DesktopOf(handle)),
                             [this](WindowId each) { return IsActive(each); });
}

bool TopWindows::FollowDesktop(TopWindow& window, bool active) {
  const WindowId handle = window.Handle();
  Add(window);
  if (IsAttended(handle)) {
    // Another program in front does not matter; a press of a person on one of
    // these windows does.
    if (active) {
      Activate(window);
    }
    return false;
  }
  if (active) {
    activation_.Enter(handle, ownership_.DesktopOf(handle));
  } else {
    activation_.Leave(handle);
  }
  return true;
}

bool TopWindows::IsAttended(WindowId handle) const {
  return !shown_ || with_person_.empty() ||
         !with_person_.contains(ownership_.DesktopOf(handle));
}

void TopWindows::PersonActs(WindowId handle) {
  const WindowId desktop = ownership_.DesktopOf(handle);
  if (!shown_ || !with_person_.insert(desktop).second) {
    return;
  }
  with_programs_pointer_.erase(desktop);
  // Back to what the computer's desktop has: the active window last, as the
  // others lose the activation first. The one pressed gets it now.
  WindowId active = 0;
  for (const WindowId each : WindowsOn(desktop)) {
    TopWindow* const window = Find(each);
    if (window && window->IsActiveOnDesktop()) {
      active = each;
    } else if (window && IsActive(each) && each != handle) {
      activation_.Leave(each);
      window->TellActive(false);
    }
  }
  if (TopWindow* const window = Find(active)) {
    Activate(*window);
  }
  TellAttended(desktop, false);
}

void TopWindows::ProgramActs(WindowId handle) {
  const WindowId desktop = ownership_.DesktopOf(handle);
  if (with_person_.erase(desktop) > 0) {
    TellAttended(desktop, true);
  }
}

void TopWindows::ProgramPoints(WindowId handle) {
  ProgramActs(handle);
  with_programs_pointer_.insert(ownership_.DesktopOf(handle));
}

bool TopWindows::HasProgramsPointer(WindowId handle) const {
  return !with_programs_pointer_.empty() &&
         with_programs_pointer_.contains(ownership_.DesktopOf(handle));
}

WindowId TopWindows::OpensOver(WindowId handle) const {
  if (!shown_ || !IsAttended(handle)) {
    return 0;
  }
  const WindowId owner = ownership_.FirstOwnerOf(handle);
  if (owner != handle) {
    return owner;
  }
  for (const WindowId each : WindowsOn(ownership_.DesktopOf(handle))) {
    if (each != handle && IsActive(each)) {
      return ownership_.FirstOwnerOf(each);
    }
  }
  return 0;
}

bool TopWindows::AreOfOneDesktop(WindowId one, WindowId other) const {
  return ownership_.DesktopOf(one) == ownership_.DesktopOf(other);
}

TopWindow* TopWindows::Find(WindowId handle) const {
  const auto found = windows_.find(handle);
  return found == windows_.end() ? nullptr : found->second;
}

WindowId TopWindows::NextAfter(WindowId handle) const {
  std::vector<WindowId> next = activation_.After(handle);
  std::erase_if(next, [&](WindowId each) {
    const TopWindow* const window = Find(each);
    return !window || closing_.contains(each) || !window->MayBeActive() ||
           ownership_.IsOwnedBy(each, handle);
  });
  // The owner gets active before any other window.
  for (WindowId owner = ownership_.OwnerOf(handle); owner;
       owner = ownership_.OwnerOf(owner)) {
    if (std::ranges::find(next, owner) != next.end()) {
      return owner;
    }
  }
  return next.empty() ? 0 : next.front();
}

std::vector<WindowId> TopWindows::WindowsOn(WindowId desktop) const {
  std::vector<WindowId> on_it;
  for (const auto& [handle, window] : windows_) {
    if (ownership_.DesktopOf(handle) == desktop) {
      on_it.push_back(handle);
    }
  }
  return on_it;
}

void TopWindows::TellAttended(WindowId desktop, bool attended) {
  for (const WindowId each : WindowsOn(desktop)) {
    if (TopWindow* const window = Find(each)) {
      window->TellAttended(attended);
    }
  }
}

}  // namespace luzarix::core::window
