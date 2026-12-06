// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_STARTUP_H_
#define LUZARIX_BROWSER_STARTUP_H_

namespace luzarix {

// The browser process has started (ChromeBrowserMainParts::PostBrowserStart):
// what the Luzarix component runs in the browser process starts here.
void OnBrowserStarted();

}  // namespace luzarix

#endif  // LUZARIX_BROWSER_STARTUP_H_
