// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/native_input.h"

#include <tuple>

#include "base/no_destructor.h"
#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/input/page_drag.h"
#include "luzarix/browser/input/pointer_route.h"
#include "luzarix/browser/input/view_host.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/events/event.h"
#include "ui/events/event_sink.h"
#include "ui/events/event_utils.h"
#include "ui/views/controls/menu/menu_controller.h"

namespace luzarix::input {

namespace {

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
  static base::NoDestructor<PointerRoute> route;
  return *route;
}

void SendMouse(const PointerTarget& target,
               ui::EventType type,
               int flags,
               int changed,
               int click_count) {
  aura::WindowTreeHost* host = HostOf(target.view);
  if (!host) {
    return;
  }
  const gfx::Point point = HostPoint(target.view, target.at);
  ui::MouseEvent event(type, point, point, ui::EventTimeForNow(), flags,
                       changed);
  if (click_count > 0) {
    event.SetClickCount(click_count);
  }
  std::ignore = host->GetEventSink()->OnEventFromSource(&event);
}

// A press outside an open menu of the browser (the context menu) closes it; an
// offscreen window's menu, which nobody sees, would stay open for good.
void CloseBrowserMenu() {
  if (views::MenuController* menu =
          views::MenuController::GetActiveInstance()) {
    menu->Cancel(views::MenuController::ExitType::kAll);
  }
}

}  // namespace

void MouseMove(content::RenderWidgetHostView* view,
               const gfx::Point& at,
               int buttons_down,
               int modifiers) {
  aura::WindowTreeHost* host = HostOf(view);
  if (host && PageDrag::Get().Move(host->window(), RootPoint(view, at),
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
                const gfx::Point& at,
                MouseButton button,
                int click_count,
                int modifiers) {
  CloseBrowserMenu();
  const int flag = ButtonFlag(button);
  const PointerTarget target = Route().Press(view, at);
  if (aura::WindowTreeHost* host = HostOf(view);
      host && button == MouseButton::kLeft && target.view == view) {
    PageDrag::Get().Press(host->window(), RootPoint(view, at));
  }
  SendMouse(target, ui::EventType::kMousePressed, flag | modifiers, flag,
            click_count);
}

void MouseRelease(content::RenderWidgetHostView* view,
                  const gfx::Point& at,
                  MouseButton button,
                  int click_count,
                  int modifiers) {
  const int flag = ButtonFlag(button);
  const PointerTarget target = Route().Release(view, at);
  aura::WindowTreeHost* host = HostOf(view);
  if (host && button == MouseButton::kLeft &&
      PageDrag::Get().Release(host->window(), RootPoint(view, at), modifiers)) {
    return;
  }
  SendMouse(target, ui::EventType::kMouseReleased, flag | modifiers, flag,
            click_count);
}

bool CarryFiles(content::RenderWidgetHostView* view,
                const gfx::Point& at,
                const std::vector<base::FilePath>& files) {
  aura::WindowTreeHost* host = HostOf(view);
  return host &&
         PageDrag::Get().Carry(host->window(), RootPoint(view, at), files);
}

void Wheel(content::RenderWidgetHostView* view,
           const gfx::Point& at,
           const gfx::Vector2d& delta,
           int modifiers) {
  const PointerTarget target = TargetAt(view, at);
  aura::WindowTreeHost* host = HostOf(target.view);
  if (!host) {
    return;
  }
  const gfx::Point point = HostPoint(target.view, target.at);
  // Platform offsets point up and left: a wheel turned towards the user is
  // negative, and the page reads it as a positive deltaY.
  ui::MouseWheelEvent event(gfx::Vector2d(-delta.x(), -delta.y()), point, point,
                            ui::EventTimeForNow(), modifiers, ui::EF_NONE);
  std::ignore = host->GetEventSink()->OnEventFromSource(&event);
}

}  // namespace luzarix::input
