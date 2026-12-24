// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/touch_input.h"

#include <tuple>

#include "base/no_destructor.h"
#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/input/page_drag.h"
#include "luzarix/browser/input/pointer_route.h"
#include "luzarix/browser/input/view_host.h"
#include "luzarix/browser/input/window_press.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/events/event.h"
#include "ui/events/event_sink.h"
#include "ui/events/event_utils.h"
#include "ui/events/pointer_details.h"
#include "ui/gfx/geometry/point_conversions.h"

namespace luzarix::input {

namespace {

ui::EventType FingerEvent(TouchAction action) {
  switch (action) {
    case TouchAction::kStart:
      return ui::EventType::kTouchPressed;
    case TouchAction::kMove:
      return ui::EventType::kTouchMoved;
    case TouchAction::kEnd:
      return ui::EventType::kTouchReleased;
    case TouchAction::kCancel:
      return ui::EventType::kTouchCancelled;
  }
}

ui::EventType PenEvent(TouchAction action) {
  switch (action) {
    case TouchAction::kStart:
      return ui::EventType::kMousePressed;
    case TouchAction::kMove:
      return ui::EventType::kMouseDragged;
    case TouchAction::kEnd:
    case TouchAction::kCancel:
      return ui::EventType::kMouseReleased;
  }
}

// What a page drags follows the contact; true when the page gets no event.
bool Drag(aura::Window* root,
          TouchAction action,
          const gfx::Point& at,
          int modifiers) {
  PageDrag& drag = PageDrag::Get();
  switch (action) {
    case TouchAction::kStart:
      drag.Press(root, at);
      return false;
    case TouchAction::kMove:
      return drag.Move(root, at, modifiers);
    case TouchAction::kEnd:
      return drag.Release(root, at, modifiers);
    case TouchAction::kCancel:
      return drag.Escape();
  }
}

// Where the contact goes: the first finger's press holds the others too.
PointerTarget Target(content::RenderWidgetHostView* view,
                     TouchAction action,
                     const gfx::PointF& at) {
  static base::NoDestructor<PointerRoute> route(PointerKind::kFinger);
  switch (action) {
    case TouchAction::kStart:
      PressWindows(view, gfx::ToRoundedPoint(at));
      return route->Press(view, at);
    case TouchAction::kMove:
      return route->Move(view, at, /*held=*/true);
    case TouchAction::kEnd:
    case TouchAction::kCancel:
      return route->Release(view, at);
  }
}

}  // namespace

bool Touch(content::RenderWidgetHostView* view,
           TouchAction action,
           const TouchContact& contact,
           int modifiers) {
  aura::WindowTreeHost* host = HostOf(view);
  if (!host) {
    return false;
  }
  const gfx::Point dragged = gfx::ToRoundedPoint(RootPoint(view, contact.at));
  if (Drag(host->window(), action, dragged, modifiers)) {
    return true;
  }
  const PointerTarget target = Target(view, action, contact.at);
  if (!target.root) {
    return false;
  }
  host = target.root->GetHost();
  const gfx::Point at = HostPoint(target.root, target.at);
  if (contact.tilt) {
    const int changed =
        action == TouchAction::kMove ? 0 : ui::EF_LEFT_MOUSE_BUTTON;
    ui::MouseEvent event(
        PenEvent(action), at, at, ui::EventTimeForNow(),
        modifiers | ui::EF_LEFT_MOUSE_BUTTON, changed,
        ui::PointerDetails(ui::EventPointerType::kPen, contact.id,
                           /*radius_x=*/0, /*radius_y=*/0, contact.force,
                           /*twist=*/0, contact.tilt->x, contact.tilt->y));
    if (changed) {
      event.SetClickCount(1);
    }
    std::ignore = host->GetEventSink()->OnEventFromSource(&event);
    return true;
  }
  const float radius = contact.radius * host->device_scale_factor();
  ui::TouchEvent event(
      FingerEvent(action), at, ui::EventTimeForNow(),
      ui::PointerDetails(ui::EventPointerType::kTouch, contact.id, radius,
                         radius, contact.force),
      modifiers);
  std::ignore = host->GetEventSink()->OnEventFromSource(&event);
  return true;
}

}  // namespace luzarix::input
