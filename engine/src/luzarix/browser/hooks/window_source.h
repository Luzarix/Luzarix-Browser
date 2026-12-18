// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_WINDOW_SOURCE_H_
#define LUZARIX_BROWSER_HOOKS_WINDOW_SOURCE_H_

#include <optional>

namespace content {
class BrowserContext;
}

// The browser window of a browser context's device model (row 4:
// outerWidth / outerHeight, screenX / screenY): Chrome's window sizer asks
// here before it places a new window of the context. //base only, so the
// window sizer can depend on it.
namespace luzarix::hooks {

struct ModelWindowBounds {
  // Outer bounds in DIPs of the virtual desktop.
  int x = 0;
  int y = 0;
  int width = 0;
  int height = 0;
  bool maximized = false;
};

using ModelWindowSource =
    std::optional<ModelWindowBounds> (*)(content::BrowserContext* context);

// Installed once by the browser component at start.
void SetModelWindowSource(ModelWindowSource source);

// The window of |context|'s model; nullopt leaves Chrome's own placement.
std::optional<ModelWindowBounds> ModelWindowFor(
    content::BrowserContext* context);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_WINDOW_SOURCE_H_
