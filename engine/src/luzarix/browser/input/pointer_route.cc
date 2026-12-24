// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/pointer_route.h"

#include <vector>

#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/input/view_host.h"
#include "luzarix/browser/window/page_popups.h"
#include "luzarix/core/frames/window_stack.h"
#include "ui/aura/client/capture_client.h"
#include "ui/aura/window.h"
#include "ui/gfx/geometry/point_conversions.h"
#include "ui/gfx/geometry/rect.h"

namespace luzarix::input {

namespace {

using window::PagePopup;

aura::Window* RootOf(content::RenderWidgetHostView* page) {
  return page->GetNativeView()->GetRootWindow();
}

PointerTarget InPage(content::RenderWidgetHostView* page, gfx::PointF at) {
  aura::Window* const root = RootOf(page);
  return {root, root ? RootPoint(page, at) : at};
}

// |at| of the page's view as a point of |popup|.
PointerTarget InPopup(content::RenderWidgetHostView* page,
                      const PagePopup& popup,
                      gfx::PointF at) {
  at += page->GetViewBounds().origin() - popup.bounds.origin();
  return {popup.root, popup.view ? RootPoint(popup.view, at) : at};
}

// The one of |popups| whose root |windows| hold; null for none.
const PagePopup* Find(const std::vector<PagePopup>& popups,
                      const aura::WindowTracker& windows) {
  for (const PagePopup& popup : popups) {
    if (windows.Contains(popup.root)) {
      return &popup;
    }
  }
  return nullptr;
}

// The one of |popups| that has the capture of the mouse; null for none.
const PagePopup* Holder(const std::vector<PagePopup>& popups,
                        aura::Window* page_root) {
  aura::client::CaptureClient* const client =
      page_root ? aura::client::GetCaptureClient(page_root) : nullptr;
  aura::Window* const holder =
      client ? client->GetGlobalCaptureWindow() : nullptr;
  if (!holder) {
    return nullptr;
  }
  for (const PagePopup& popup : popups) {
    if (popup.root == holder->GetRootWindow()) {
      return &popup;
    }
  }
  return nullptr;
}

const PagePopup* Topmost(const std::vector<PagePopup>& popups, gfx::PointF at) {
  std::vector<core::frames::WindowPlace> places;
  for (const PagePopup& popup : popups) {
    places.push_back({popup.bounds.x(), popup.bounds.y(), popup.bounds.width(),
                      popup.bounds.height()});
  }
  const gfx::Point point = gfx::ToFlooredPoint(at);
  const auto found =
      core::frames::TopmostAt(places, point.x(), point.y());
  return found ? &popups[*found] : nullptr;
}

}  // namespace

PointerTarget TargetAt(content::RenderWidgetHostView* page,
                       gfx::PointF at,
                       PointerKind kind) {
  const std::vector<PagePopup> popups = window::OpenPopups(page);
  const PagePopup* popup =
      kind == PointerKind::kMouse ? Holder(popups, RootOf(page)) : nullptr;
  if (!popup) {
    popup =
        Topmost(popups, at + page->GetViewBounds().origin().OffsetFromOrigin());
  }
  return popup ? InPopup(page, *popup, at) : InPage(page, at);
}

PointerRoute::PointerRoute(PointerKind kind) : kind_(kind) {}

PointerRoute::~PointerRoute() = default;

PointerTarget PointerRoute::Press(content::RenderWidgetHostView* page,
                                  gfx::PointF at) {
  const PointerTarget target = TargetAt(page, at, kind_);
  pressed_.RemoveAll();
  if (target.root) {
    pressed_.Add(target.root);
  }
  return target;
}

PointerTarget PointerRoute::Move(content::RenderWidgetHostView* page,
                                 gfx::PointF at,
                                 bool held) {
  if (!held) {
    pressed_.RemoveAll();
  } else if (pressed_.Contains(RootOf(page))) {
    return InPage(page, at);
  } else {
    const std::vector<PagePopup> popups = window::OpenPopups(page);
    if (const PagePopup* popup = Find(popups, pressed_)) {
      return InPopup(page, *popup, at);
    }
  }
  return TargetAt(page, at, kind_);
}

PointerTarget PointerRoute::Release(content::RenderWidgetHostView* page,
                                    gfx::PointF at) {
  const PointerTarget target = Move(page, at, /*held=*/true);
  pressed_.RemoveAll();
  return target;
}

std::optional<PointerTarget> PointerRoute::Leave(
    content::RenderWidgetHostView* page,
    gfx::PointF at,
    const PointerTarget& target) {
  if (!target.root || over_.Contains(target.root)) {
    return std::nullopt;
  }
  std::optional<PointerTarget> left;
  if (over_.Contains(RootOf(page))) {
    left = InPage(page, at);
  } else {
    const std::vector<PagePopup> popups = window::OpenPopups(page);
    if (const PagePopup* popup = Find(popups, over_)) {
      left = InPopup(page, *popup, at);
    }
  }
  over_.RemoveAll();
  over_.Add(target.root);
  return left;
}

}  // namespace luzarix::input
