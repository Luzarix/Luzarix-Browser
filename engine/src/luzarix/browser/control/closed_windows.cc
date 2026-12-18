// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/closed_windows.h"

#include <utility>

#include "chrome/browser/lifetime/browser_shutdown.h"
#include "chrome/browser/profiles/profile.h"
#include "chrome/browser/ui/browser_window/public/browser_window_interface.h"
#include "chrome/browser/ui/browser_window/public/global_browser_collection.h"
#include "luzarix/browser/window/window_mode.h"

namespace luzarix::control {

namespace {

bool SameProfile(BrowserWindowInterface* browser, Profile* profile) {
  return browser->GetProfile()->GetOriginalProfile() ==
         profile->GetOriginalProfile();
}

}  // namespace

ClosedWindowsWatcher::ClosedWindowsWatcher(Callback on_last_window_closed)
    : on_last_window_closed_(std::move(on_last_window_closed)) {
  observation_.Observe(GlobalBrowserCollection::GetInstance());
}

ClosedWindowsWatcher::~ClosedWindowsWatcher() = default;

void ClosedWindowsWatcher::OnBrowserClosed(BrowserWindowInterface* browser) {
  if (window::IsOffscreen() || browser_shutdown::HasShutdownStarted()) {
    return;
  }
  Profile* profile = browser->GetProfile()->GetOriginalProfile();
  bool other_window = false;
  GlobalBrowserCollection::GetInstance()->ForEach(
      [&](BrowserWindowInterface* each) {
        other_window = each != browser && SameProfile(each, profile);
        return !other_window;
      });
  if (!other_window) {
    on_last_window_closed_.Run(profile);
  }
}

bool HasOpenWindows(Profile* profile) {
  bool found = false;
  GlobalBrowserCollection::GetInstance()->ForEach(
      [&](BrowserWindowInterface* each) {
        found = SameProfile(each, profile);
        return !found;
      });
  return found;
}

}  // namespace luzarix::control
