// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_PAGE_PREFERENCES_H_
#define LUZARIX_BROWSER_MODEL_PAGE_PREFERENCES_H_

#include <optional>

#include "luzarix/browser/hooks/window_source.h"

namespace blink::web_pref {
struct WebPreferences;
}

namespace content {
class BrowserContext;
}

namespace luzarix::model {

// The model's input class (`touch`, row 23) and theme (`media_queries`,
// row 24) in |prefs|, in place of the host's devices and settings; a surface
// left native keeps Chrome's values. The `prefers-reduced-transparency` the
// model does not describe is Chrome's default (no preference), never the
// host's setting.
void ApplyModelWebPreferences(content::BrowserContext* context,
                              blink::web_pref::WebPreferences& prefs);

// The browser window of |context|'s model (`screen`, row 4); nullopt when the
// model names none.
std::optional<hooks::ModelWindowBounds> ModelWindowOfContext(
    content::BrowserContext* context);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_PAGE_PREFERENCES_H_
