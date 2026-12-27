// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CHROME_DEFAULTS_H_
#define LUZARIX_BROWSER_CONTROL_CHROME_DEFAULTS_H_

class PrefService;

namespace luzarix::control {

// Gives the settings a page can notice Google Chrome's defaults again:
// ungoogled-chromium turns them off, which breaks signing in with another
// site's account and tells a page that this is not Chrome; and the address bar
// looks as in Chrome. A setting the user changed stays as it is.
void RestoreChromeDefaults(PrefService& preferences);

// Nobody adds a profile or a guest in a window of the browser: only a context
// has a device model (`local_state` is the host's).
void RefuseOtherProfiles(PrefService& local_state);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CHROME_DEFAULTS_H_
