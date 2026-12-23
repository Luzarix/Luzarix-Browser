// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/view_host.h"

#include "content/public/browser/render_widget_host_view.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"

namespace luzarix::input {

aura::WindowTreeHost* HostOf(content::RenderWidgetHostView* view) {
  aura::Window* window = view ? view->GetNativeView() : nullptr;
  return window ? window->GetHost() : nullptr;
}

gfx::Point RootPoint(content::RenderWidgetHostView* view, gfx::Point at) {
  aura::Window* window = view->GetNativeView();
  aura::Window::ConvertPointToTarget(window, window->GetRootWindow(), &at);
  return at;
}

gfx::Point HostPoint(content::RenderWidgetHostView* view, gfx::Point at) {
  gfx::Point point = RootPoint(view, at);
  HostOf(view)->ConvertDIPToPixels(&point);
  return point;
}

}  // namespace luzarix::input
