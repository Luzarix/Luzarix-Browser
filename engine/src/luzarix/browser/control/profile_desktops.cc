// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/profile_desktops.h"

#include "base/functional/bind.h"
#include "chrome/browser/profiles/profile.h"
#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "chrome/browser/ui/browser_window/public/global_browser_collection.h"
#include "luzarix/browser/window/window_activation.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/base/base_window.h"

namespace luzarix::control {

namespace {

// The handle of the browser's window; 0 while it is made or closed.
window::WindowId HandleOf(BrowserWindowInterface* browser) {
  const ui::BaseWindow* const shown = browser->GetWindow();
  aura::Window* const native = shown ? shown->GetNativeWindow() : nullptr;
  aura::WindowTreeHost* const host = native ? native->GetHost() : nullptr;
  return host ? reinterpret_cast<window::WindowId>(host->GetAcceleratedWidget())
              : 0;
}

window::WindowId DesktopOfProfile(window::WindowId handle) {
  window::WindowId desktop = 0;
  GlobalBrowserCollection::GetInstance()->ForEach(
      [&](BrowserWindowInterface* each) {
        if (HandleOf(each) == handle) {
          desktop = reinterpret_cast<window::WindowId>(
              each->GetProfile()->GetOriginalProfile());
        }
        return !desktop;
      });
  return desktop;
}

}  // namespace

void StartProfileDesktops() {
  window::SetDesktopFinder(base::BindRepeating(&DesktopOfProfile));
}

void StopProfileDesktops() {
  window::SetDesktopFinder(window::DesktopFinder());
}

}  // namespace luzarix::control
