// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/native_input.h"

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
#include "ui/gfx/geometry/point_conversions.h"

namespace luzarix::input {

namespace {

// |at| of the view as whole DIPs of its window, which a drag counts in.
gfx::Point DragPoint(content::RenderWidgetHostView* view,
                     const gfx::PointF& at) {
  return gfx::ToRoundedPoint(RootPoint(view, at));
}

int ButtonFlag(MouseButton button) {
  switch (button) {
    case MouseButton::kLeft:
      return ui::EF_LEFT_MOUSE_BUTTON;
    case MouseButton::kMiddle:
      return ui::EF_MIDDLE_MOUSE_BUTTON;
    case MouseButton::kRight:
      return ui::EF_RIGHT_MOUSE_BUTTON;
    case MouseButton::kBack:
      return ui::EF_BACK_MOUSE_BUTTON;
    case MouseButton::kForward:
      return ui::EF_FORWARD_MOUSE_BUTTON;
  }
}

PointerRoute& Route() {
  static base::NoDestructor<PointerRoute> route(PointerKind::kMouse);
  return *route;
}

void SendMouse(const PointerTarget& target,
               ui::EventType type,
               int flags,
               int changed,
               int click_count) {
  if (!target.root) {
    return;
  }
  const gfx::Point point = HostPoint(target.root, target.at);
  ui::MouseEvent event(type, point, point, ui::EventTimeForNow(), flags,
                       changed);
  if (click_count > 0) {
    event.SetClickCount(click_count);
  }
  std::ignore =
      target.root->GetHost()->GetEventSink()->OnEventFromSource(&event);
}

}  // namespace

void MouseMove(content::RenderWidgetHostView* view,
               const gfx::PointF& at,
               int buttons_down,
               int modifiers) {
  aura::WindowTreeHost* host = HostOf(view);
  if (host && PageDrag::Get().Move(host->window(), DragPoint(view, at),
                                   buttons_down | modifiers)) {
    return;
  }
  const PointerTarget target = Route().Move(view, at, buttons_down != 0);
  if (const auto left = Route().Leave(view, at, target)) {
    SendMouse(*left, ui::EventType::kMouseExited, modifiers, 0, 0);
  }
  SendMouse(
      target,
      buttons_down ? ui::EventType::kMouseDragged : ui::EventType::kMouseMoved,
      buttons_down | modifiers, 0, 0);
}

void MousePress(content::RenderWidgetHostView* view,
                const gfx::PointF& at,
                MouseButton button,
                int click_count,
                int modifiers) {
  if (HostOf(view)) {
    PressWindows(view, gfx::ToRoundedPoint(at));
  }
  const int flag = ButtonFlag(button);
  const PointerTarget target = Route().Press(view, at);
  if (aura::WindowTreeHost* host = HostOf(view);
      host && button == MouseButton::kLeft && target.root == host->window()) {
    PageDrag::Get().Press(host->window(), DragPoint(view, at));
  }
  SendMouse(target, ui::EventType::kMousePressed, flag | modifiers, flag,
            click_count);
}

void MouseRelease(content::RenderWidgetHostView* view,
                  const gfx::PointF& at,
                  MouseButton button,
                  int click_count,
                  int modifiers) {
  const int flag = ButtonFlag(button);
  const PointerTarget target = Route().Release(view, at);
  aura::WindowTreeHost* host = HostOf(view);
  if (host && button == MouseButton::kLeft &&
      PageDrag::Get().Release(host->window(), DragPoint(view, at), modifiers)) {
    return;
  }
  SendMouse(target, ui::EventType::kMouseReleased, flag | modifiers, flag,
            click_count);
}

bool CarryFiles(content::RenderWidgetHostView* view,
                const gfx::PointF& at,
                const std::vector<base::FilePath>& files) {
  aura::WindowTreeHost* host = HostOf(view);
  return host &&
         PageDrag::Get().Carry(host->window(), DragPoint(view, at), files);
}

void Wheel(content::RenderWidgetHostView* view,
           const gfx::PointF& at,
           const gfx::Vector2d& delta,
           int modifiers) {
  if (!HostOf(view)) {
    return;
  }
  const PointerTarget target = TargetAt(view, at, PointerKind::kMouse);
  const gfx::Point point = HostPoint(target.root, target.at);
  // Platform offsets point up and left: a wheel turned towards the user is
  // negative, and the page reads it as a positive deltaY.
  ui::MouseWheelEvent event(gfx::Vector2d(-delta.x(), -delta.y()), point, point,
                            ui::EventTimeForNow(), modifiers, ui::EF_NONE);
  std::ignore =
      target.root->GetHost()->GetEventSink()->OnEventFromSource(&event);
}

}  // namespace luzarix::input
