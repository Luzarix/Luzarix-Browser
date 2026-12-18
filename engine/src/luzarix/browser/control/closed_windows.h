// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CLOSED_WINDOWS_H_
#define LUZARIX_BROWSER_CONTROL_CLOSED_WINDOWS_H_

#include "base/functional/callback.h"
#include "base/scoped_observation.h"
#include "chrome/browser/ui/browser_window/public/browser_collection.h"
#include "chrome/browser/ui/browser_window/public/browser_collection_observer.h"

class Profile;

namespace luzarix::control {

// Notices that the user closed the last window of a profile in a visible host
// (lbc/1 `host.windows_closed`): the service then stops the profile as
// `profiles.stop` does. Offscreen windows are never closed by a user, and the
// windows closed while the browser shuts down are not reported.
class ClosedWindowsWatcher : public BrowserCollectionObserver {
 public:
  using Callback = base::RepeatingCallback<void(Profile* profile)>;

  explicit ClosedWindowsWatcher(Callback on_last_window_closed);
  ClosedWindowsWatcher(const ClosedWindowsWatcher&) = delete;
  ClosedWindowsWatcher& operator=(const ClosedWindowsWatcher&) = delete;
  ~ClosedWindowsWatcher() override;

 private:
  // BrowserCollectionObserver:
  void OnBrowserClosed(BrowserWindowInterface* browser) override;

  Callback on_last_window_closed_;
  base::ScopedObservation<BrowserCollection, BrowserCollectionObserver>
      observation_{this};
};

// Whether |profile| (or its incognito profile) has a browser window open.
bool HasOpenWindows(Profile* profile);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CLOSED_WINDOWS_H_
