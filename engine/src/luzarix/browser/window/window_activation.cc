// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/window_activation.h"

#include <utility>

#include "base/functional/callback.h"
#include "base/no_destructor.h"

namespace luzarix::window {

namespace {

DesktopFinder& Finder() {
  static base::NoDestructor<DesktopFinder> finder;
  return *finder;
}

}  // namespace

core::window::Activation& OffscreenActivation() {
  static base::NoDestructor<core::window::Activation> activation;
  return *activation;
}

void SetDesktopFinder(DesktopFinder finder) {
  Finder() = std::move(finder);
}

WindowId KnownDesktop(WindowId native_window) {
  return Finder() ? Finder().Run(native_window) : 0;
}

}  // namespace luzarix::window
