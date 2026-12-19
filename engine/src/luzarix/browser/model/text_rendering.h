// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_TEXT_RENDERING_H_
#define LUZARIX_BROWSER_MODEL_TEXT_RENDERING_H_

namespace blink {
struct RendererPreferences;
}

namespace content {
class BrowserContext;
}

namespace luzarix::model {

// The model's text settings (ADR 0010) in a renderer's preferences, as Chrome
// sets them from a Windows PC's font smoothing and ClearType tuner: smoothing
// on / off, subpixel order, contrast and gamma (Skia's defaults when never
// tuned, whatever the host's own settings are).
void ApplyModelTextRendering(content::BrowserContext* context,
                             blink::RendererPreferences& prefs);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_TEXT_RENDERING_H_
