// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_STARTUP_H_
#define LUZARIX_BROWSER_STARTUP_H_

namespace content {
class RenderProcessHost;
}

namespace luzarix {

// The browser process starts (ChromeBrowserMainParts::PreCreateThreads):
// before any profile, network context or renderer process exists.
void OnBrowserProcessStarting();

// The browser process has started (ChromeBrowserMainParts::PostBrowserStart):
// what the Luzarix component runs in the browser process starts here.
void OnBrowserStarted();

// Whether the storage service runs in the browser process: a host the service
// controls opens profile folders outside its user data folder, and a sandboxed
// storage service reaches nothing outside that folder (local storage of such a
// profile never opened). Chrome's own choice otherwise.
bool StorageServiceInBrowserProcess();

// A renderer process is about to launch
// (ChromeContentBrowserClient::RenderProcessWillLaunch).
void OnRenderProcessWillLaunch(content::RenderProcessHost* host);

}  // namespace luzarix

#endif  // LUZARIX_BROWSER_STARTUP_H_
