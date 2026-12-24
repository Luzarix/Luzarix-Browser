// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/view_host.h"

#include "content/public/browser/render_widget_host_view.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/gfx/geometry/point_conversions.h"

namespace luzarix::input {

aura::WindowTreeHost* HostOf(content::RenderWidgetHostView* view) {
  aura::Window* window = view ? view->GetNativeView() : nullptr;
  return window ? window->GetHost() : nullptr;
}

gfx::PointF RootPoint(content::RenderWidgetHostView* view, gfx::PointF at) {
  aura::Window* window = view->GetNativeView();
  aura::Window::ConvertPointToTarget(window, window->GetRootWindow(), &at);
  return at;
}

gfx::Point HostPoint(aura::Window* root, gfx::PointF at) {
  root->GetHost()->ConvertDIPToPixels(&at);
  return gfx::ToRoundedPoint(at);
}

}  // namespace luzarix::input
