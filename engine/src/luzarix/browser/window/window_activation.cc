// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/window_activation.h"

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

WindowId OwnerOf(WindowId window) {
#if BUILDFLAG(IS_WIN)
  return reinterpret_cast<WindowId>(
      ::GetWindow(reinterpret_cast<HWND>(window), GW_OWNER));
#else
  return 0;
#endif
}

}  // namespace

core::window::TopWindows& AllTopWindows() {
  static base::NoDestructor<core::window::TopWindows> windows(
      /*shown=*/!IsOffscreen(), &OwnerOf);
  return *windows;
}

void LeaveWhenHidden(WindowId window) {
  base::SingleThreadTaskRunner::GetCurrentDefault()->PostTask(
      FROM_HERE,
      base::BindOnce([](WindowId left) { AllTopWindows().LeaveIfHidden(left); },
                     window));
}

}  // namespace luzarix::window
