// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_RENDERER_PREFERENCES_SOURCE_H_
#define LUZARIX_BROWSER_HOOKS_RENDERER_PREFERENCES_SOURCE_H_

namespace blink {
struct RendererPreferences;
}

namespace content {
class BrowserContext;
}

// How a browser context's device model draws text (ADR 0010): Chrome asks here
// right after it read the system's font settings into a page's or a worker's
// renderer preferences, so every renderer of the profile draws text with the
// model's smoothing, contrast and gamma, DOM and canvas alike. No dependency
// on content.
namespace luzarix::hooks {

using RendererPreferencesSource =
    void (*)(content::BrowserContext* context,
             blink::RendererPreferences& prefs);

// Installed once by the browser component at start.
void SetRendererPreferencesSource(RendererPreferencesSource source);

// Writes the model's text settings of |context| into |prefs|; leaves the
// system's without a model, without text settings or with the surface left
// native.
void ApplyModelRendererPreferences(content::BrowserContext* context,
                                   blink::RendererPreferences& prefs);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_RENDERER_PREFERENCES_SOURCE_H_
