// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/pointer_route.h"

#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/window/page_popups.h"
#include "ui/aura/window.h"
#include "ui/gfx/geometry/rect.h"

namespace luzarix::input {

namespace {

// |at| of the page's view as a point of its |popup|.
PointerTarget InPopup(content::RenderWidgetHostView* page,
                      content::RenderWidgetHostView* popup,
                      gfx::Point at) {
  at += page->GetViewBounds().origin() - popup->GetViewBounds().origin();
  return {popup, at};
}

}  // namespace

PointerTarget TargetAt(content::RenderWidgetHostView* page, gfx::Point at) {
  if (content::RenderWidgetHostView* popup = window::OpenPopup(page)) {
    const PointerTarget target = InPopup(page, popup, at);
    if (gfx::Rect(popup->GetViewBounds().size()).Contains(target.at)) {
      return target;
    }
  }
  return {page, at};
}

PointerRoute::PointerRoute() = default;

PointerRoute::~PointerRoute() = default;

PointerTarget PointerRoute::Press(content::RenderWidgetHostView* page,
                                  gfx::Point at) {
  const PointerTarget target = TargetAt(page, at);
  pressed_.RemoveAll();
  pressed_.Add(target.view->GetNativeView());
  return target;
}

PointerTarget PointerRoute::Move(content::RenderWidgetHostView* page,
                                 gfx::Point at,
                                 bool held) {
  if (!held) {
    pressed_.RemoveAll();
  } else if (pressed_.Contains(page->GetNativeView())) {
    return {page, at};
  } else if (content::RenderWidgetHostView* popup = window::OpenPopup(page);
             popup && pressed_.Contains(popup->GetNativeView())) {
    return InPopup(page, popup, at);
  }
  return TargetAt(page, at);
}

PointerTarget PointerRoute::Release(content::RenderWidgetHostView* page,
                                    gfx::Point at) {
  const PointerTarget target = Move(page, at, /*held=*/true);
  pressed_.RemoveAll();
  return target;
}

std::optional<PointerTarget> PointerRoute::Leave(
    content::RenderWidgetHostView* page,
    gfx::Point at,
    const PointerTarget& target) {
  if (over_.Contains(target.view->GetNativeView())) {
    return std::nullopt;
  }
  std::optional<PointerTarget> left;
  if (over_.Contains(page->GetNativeView())) {
    left = {page, at};
  } else if (content::RenderWidgetHostView* popup = window::OpenPopup(page);
             popup && over_.Contains(popup->GetNativeView())) {
    left = InPopup(page, popup, at);
  }
  over_.RemoveAll();
  over_.Add(target.view->GetNativeView());
  return left;
}

}  // namespace luzarix::input
