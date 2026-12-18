// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/native_input.h"

#include <optional>
#include <tuple>

#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/input/key_mapping.h"
#include "ui/aura/client/focus_client.h"
#include "ui/aura/env.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/base/ime/composition_text.h"
#include "ui/base/ime/input_method.h"
#include "ui/base/ime/text_input_client.h"
#include "ui/events/event.h"
#include "ui/events/event_sink.h"
#include "ui/events/event_utils.h"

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
  }
}

aura::WindowTreeHost* HostOf(content::RenderWidgetHostView* view) {
  aura::Window* window = view ? view->GetNativeView() : nullptr;
  return window ? window->GetHost() : nullptr;
}

// |at| in CSS pixels of the view, as host pixels.
gfx::Point HostPoint(content::RenderWidgetHostView* view, gfx::Point at) {
  aura::Window* window = view->GetNativeView();
  aura::Window::ConvertPointToTarget(window, window->GetRootWindow(), &at);
  window->GetHost()->ConvertDIPToPixels(&at);
  return at;
}

void SendMouse(content::RenderWidgetHostView* view,
               ui::EventType type,
               const gfx::Point& at,
               int flags,
               int changed,
               int click_count) {
  aura::WindowTreeHost* host = HostOf(view);
  if (!host) {
    return;
  }
  const gfx::Point point = HostPoint(view, at);
  ui::MouseEvent event(type, point, point, ui::EventTimeForNow(), flags,
                       changed);
  if (click_count > 0) {
    event.SetClickCount(click_count);
  }
  std::ignore = host->GetEventSink()->OnEventFromSource(&event);
}

void DispatchKey(ui::InputMethod* input_method, ui::KeyEvent event) {
  std::ignore = input_method->DispatchKeyEvent(&event);
}

// The window that has the keyboard, as on the platform: the newest shown
// window host with a focused window (a dialog), else the page's own. A page's
// popup (<select>, the date picker) never takes the focus: the page's view
// forwards keys to it; an open menu takes them from the page's window too.
aura::WindowTreeHost* KeyboardHost(content::RenderWidgetHostView* view) {
  aura::WindowTreeHost* chosen = HostOf(view);
  for (aura::WindowTreeHost* host :
       aura::Env::GetInstance()->window_tree_hosts()) {
    aura::client::FocusClient* focus =
        aura::client::GetFocusClient(host->window());
    if (host->window()->IsVisible() && focus && focus->GetFocusedWindow()) {
      chosen = host;
    }
  }
  return chosen;
}

ui::TextInputClient* TextClientOf(content::RenderWidgetHostView* view) {
  aura::WindowTreeHost* host = HostOf(view);
  return host ? host->GetInputMethod()->GetTextInputClient() : nullptr;
}

}  // namespace

void MouseMove(content::RenderWidgetHostView* view,
               const gfx::Point& at,
               int buttons_down) {
  SendMouse(
      view,
      buttons_down ? ui::EventType::kMouseDragged : ui::EventType::kMouseMoved,
      at, buttons_down, 0, 0);
}

void MousePress(content::RenderWidgetHostView* view,
                const gfx::Point& at,
                MouseButton button,
                int click_count) {
  const int flag = ButtonFlag(button);
  SendMouse(view, ui::EventType::kMousePressed, at, flag, flag, click_count);
}

void MouseRelease(content::RenderWidgetHostView* view,
                  const gfx::Point& at,
                  MouseButton button,
                  int click_count) {
  const int flag = ButtonFlag(button);
  SendMouse(view, ui::EventType::kMouseReleased, at, flag, flag, click_count);
}

void Wheel(content::RenderWidgetHostView* view,
           const gfx::Point& at,
           const gfx::Vector2d& delta) {
  aura::WindowTreeHost* host = HostOf(view);
  if (!host) {
    return;
  }
  const gfx::Point point = HostPoint(view, at);
  // Platform offsets point up and left: a wheel turned towards the user is
  // negative, and the page reads it as a positive deltaY.
  ui::MouseWheelEvent event(gfx::Vector2d(-delta.x(), -delta.y()), point, point,
                            ui::EventTimeForNow(), ui::EF_NONE, ui::EF_NONE);
  std::ignore = host->GetEventSink()->OnEventFromSource(&event);
}

bool PressKey(content::RenderWidgetHostView* view,
              std::string_view code,
              std::string_view layout,
              int modifiers) {
  aura::WindowTreeHost* host = HostOf(view) ? KeyboardHost(view) : nullptr;
  const std::optional<MappedKey> key =
      MapKey(code, layout, modifiers & ui::EF_SHIFT_DOWN);
  if (!host || !key) {
    return false;
  }
  ui::InputMethod* input_method = host->GetInputMethod();
  DispatchKey(
      input_method,
      ui::KeyEvent(ui::EventType::kKeyPressed, key->key_code, key->dom_code,
                   modifiers, key->dom_key, ui::EventTimeForNow()));
  // The platform's WM_CHAR: the typed character, unless a shortcut.
  const bool shortcut = modifiers & (ui::EF_CONTROL_DOWN | ui::EF_ALT_DOWN);
  if (key->character && !shortcut) {
    DispatchKey(input_method,
                ui::KeyEvent(ui::EventType::kKeyPressed, key->key_code,
                             key->dom_code, modifiers, key->dom_key,
                             ui::EventTimeForNow(), /*is_char=*/true));
  }
  DispatchKey(
      input_method,
      ui::KeyEvent(ui::EventType::kKeyReleased, key->key_code, key->dom_code,
                   modifiers, key->dom_key, ui::EventTimeForNow()));
  return true;
}

void ComposeText(content::RenderWidgetHostView* view,
                 const std::u16string& text) {
  ui::TextInputClient* client = TextClientOf(view);
  if (!client) {
    return;
  }
  ui::CompositionText composition;
  composition.text = text;
  composition.selection = gfx::Range(text.size());
  client->SetCompositionText(composition);
}

void CommitText(content::RenderWidgetHostView* view,
                const std::u16string& text) {
  ui::TextInputClient* client = TextClientOf(view);
  if (!client) {
    return;
  }
  client->InsertText(
      text,
      ui::TextInputClient::InsertTextCursorBehavior::kMoveCursorAfterText);
}

}  // namespace luzarix::input
