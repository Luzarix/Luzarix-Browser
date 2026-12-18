// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_WEB_PREFERENCES_SOURCE_H_
#define LUZARIX_BROWSER_HOOKS_WEB_PREFERENCES_SOURCE_H_

namespace blink::web_pref {
struct WebPreferences;
}

namespace content {
class BrowserContext;
}

// The web preferences of a browser context's device model (rows 23, 24):
// navigator.maxTouchPoints, the pointer and hover media features, the
// colour scheme and accessibility preferences. Content asks here every time
// it stores a page's preferences, after Chrome computed its own from the
// host, so pages, frames and the Sec-CH-Prefers-* request headers see the
// model's values. No dependency on content.
namespace luzarix::hooks {

using WebPreferencesSource =
    void (*)(content::BrowserContext* context,
             blink::web_pref::WebPreferences& prefs);

// Installed once by the browser component at start.
void SetWebPreferencesSource(WebPreferencesSource source);

// Writes the model's values of |context| into |prefs|; leaves Chrome's own
// without a model or with the surfaces left native.
void ApplyModelWebPreferences(content::BrowserContext* context,
                              blink::web_pref::WebPreferences& prefs);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_WEB_PREFERENCES_SOURCE_H_
