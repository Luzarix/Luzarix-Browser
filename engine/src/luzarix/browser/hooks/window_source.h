// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_WINDOW_SOURCE_H_
#define LUZARIX_BROWSER_HOOKS_WINDOW_SOURCE_H_

#include <optional>

#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/geometry/size.h"

namespace content {
class BrowserContext;
}

// The browser window of a browser context's device model (row 4:
// outerWidth / outerHeight, screenX / screenY): Chrome's window sizer asks
// here before it places the first window of the context. //base and geometry
// only, so the window sizer can depend on it.
namespace luzarix::hooks {

struct ModelWindow {
  // Outer bounds in DIPs of the virtual desktop.
  gfx::Rect bounds;
  bool maximized = false;
  // The screen it is on, and what the taskbar leaves of that.
  gfx::Size screen;
  gfx::Size available;
};

using ModelWindowSource =
    std::optional<ModelWindow> (*)(content::BrowserContext* context);

// Installed once by the browser component at start.
void SetModelWindowSource(ModelWindowSource source);

// The window of |context|'s model; nullopt leaves Chrome's own placement.
std::optional<ModelWindow> ModelWindowFor(content::BrowserContext* context);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_WINDOW_SOURCE_H_
