// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/window_activation.h"

#include <map>

#include "base/functional/bind.h"
#include "base/no_destructor.h"
#include "base/task/single_thread_task_runner.h"
#include "build/build_config.h"
#include "luzarix/browser/window/window_mode.h"

#if BUILDFLAG(IS_WIN)
#include <windows.h>
#endif

namespace luzarix::window {

namespace {

using Owners = std::map<WindowId, WindowId>;

Owners& NotedOwners() {
  static base::NoDestructor<Owners> owners;
  return *owners;
}

bool Exists(WindowId window) {
#if BUILDFLAG(IS_WIN)
  return ::IsWindow(reinterpret_cast<HWND>(window));
#else
  return true;
#endif
}

WindowId OwnerOf(WindowId window) {
#if BUILDFLAG(IS_WIN)
  if (const HWND owner =
          ::GetWindow(reinterpret_cast<HWND>(window), GW_OWNER)) {
    return reinterpret_cast<WindowId>(owner);
  }
#endif
  const Owners& noted = NotedOwners();
  const auto found = noted.find(window);
  return found == noted.end() ? 0 : found->second;
}

}  // namespace

core::window::TopWindows& AllTopWindows() {
  static base::NoDestructor<core::window::TopWindows> windows(
      /*shown=*/!IsOffscreen(), &OwnerOf);
  return *windows;
}

void NoteOwner(WindowId window, WindowId owner) {
  Owners& noted = NotedOwners();
  std::erase_if(noted, [](const auto& entry) { return !Exists(entry.first); });
  noted.insert_or_assign(window, owner);
}

void LeaveWhenHidden(WindowId window) {
  base::SingleThreadTaskRunner::GetCurrentDefault()->PostTask(
      FROM_HERE,
      base::BindOnce([](WindowId left) { AllTopWindows().LeaveIfHidden(left); },
                     window));
}

}  // namespace luzarix::window
