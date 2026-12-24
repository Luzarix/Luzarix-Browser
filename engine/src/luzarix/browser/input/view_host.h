// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_VIEW_HOST_H_
#define LUZARIX_BROWSER_INPUT_VIEW_HOST_H_

#include "ui/gfx/geometry/point.h"
#include "ui/gfx/geometry/point_f.h"

namespace aura {
class Window;
class WindowTreeHost;
}  // namespace aura

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::input {

// The platform window |view| is shown in; null for a view without one.
aura::WindowTreeHost* HostOf(content::RenderWidgetHostView* view);

// |at|, in CSS pixels of |view|, which is shown in a window, as DIPs of the
// window.
gfx::PointF RootPoint(content::RenderWidgetHostView* view, gfx::PointF at);

// |at|, in DIPs of the window whose root is |root|, as the pixel its platform
// events name: on a scaled screen a mouse stands between CSS pixels too.
gfx::Point HostPoint(aura::Window* root, gfx::PointF at);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_VIEW_HOST_H_
