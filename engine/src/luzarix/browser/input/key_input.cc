// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/key_input.h"

#include <optional>
#include <tuple>
#include <utility>

#include "luzarix/browser/input/page_drag.h"
#include "luzarix/browser/input/view_host.h"
#include "ui/aura/client/focus_client.h"
#include "ui/aura/env.h"
#include "ui/aura/window.h"
#include "ui/aura/window_tree_host.h"
#include "ui/base/ime/input_method.h"
#include "ui/base/ime/text_input_client.h"
#include "ui/events/event.h"
#include "ui/events/event_utils.h"

namespace luzarix::input {

namespace {

void DispatchKey(ui::InputMethod* input_method, ui::KeyEvent event) {
  std::ignore = input_method->DispatchKeyEvent(&event);
}

// What the platform's WM_CHAR brings to a page. Not through DispatchKeyEvent():
// it makes a message of the event and takes the modifiers back from the
// computer's own keyboard, on which another person may be typing.
void InsertCharacter(ui::InputMethod* input_method,
                     const MappedKey& key,
                     int flags,
                     char16_t character) {
  if (ui::TextInputClient* client = input_method->GetTextInputClient()) {
    client->InsertChar(ui::KeyEvent(
        ui::EventType::kKeyPressed, key.key_code, key.dom_code, flags,
        ui::DomKey::FromCharacter(character), ui::EventTimeForNow(),
        /*is_char=*/true));
  }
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

ui::InputMethod* KeyboardOf(content::RenderWidgetHostView* view) {
  aura::WindowTreeHost* host = HostOf(view) ? KeyboardHost(view) : nullptr;
  return host ? host->GetInputMethod() : nullptr;
}

int ModifierFlagOf(const MappedKey& key) {
  if (key.dom_key == ui::DomKey::ALT_GRAPH) {
    return ui::EF_ALTGR_DOWN;
  }
  switch (key.key_code) {
    case ui::VKEY_SHIFT:
      return ui::EF_SHIFT_DOWN;
    case ui::VKEY_CONTROL:
      return ui::EF_CONTROL_DOWN;
    case ui::VKEY_MENU:
      return ui::EF_ALT_DOWN;
    case ui::VKEY_LWIN:
      return ui::EF_COMMAND_DOWN;
    default:
      return ui::EF_NONE;
  }
}

// The left Control of an AltGr press or release (Windows makes AltGr of
// both), with the modifiers held around it.
void DispatchControlOfAltGraph(ui::InputMethod* input_method,
                               ui::EventType type,
                               int flags) {
  DispatchKey(input_method,
              ui::KeyEvent(type, ui::VKEY_CONTROL, ui::DomCode::CONTROL_LEFT,
                           flags, ui::DomKey::CONTROL, ui::EventTimeForNow()));
}

// The characters a press types: with the accent of the dead key before it,
// what both make, or one after the other when they make nothing. The platform
// keeps that accent for the whole keyboard.
std::u16string TypedBy(const MappedKey& key,
                       const core::KeyboardLayout& layout) {
  static char16_t waiting_accent = 0;
  const char16_t accent = std::exchange(waiting_accent, 0);
  if (!accent) {
    if (key.dead) {
      waiting_accent = key.character;
      return std::u16string();
    }
    return std::u16string(1, key.character);
  }
  const char16_t composed = core::Compose(layout, accent, key.character);
  return composed ? std::u16string(1, composed)
                  : std::u16string({accent, key.character});
}

}  // namespace

bool KeyDown(content::RenderWidgetHostView* view,
             const MappedKey& key,
             int modifiers,
             const core::KeyboardLayout& layout,
             const ImeStep* ime) {
  if (key.key_code == ui::VKEY_ESCAPE && PageDrag::Get().Escape()) {
    return true;
  }
  ui::InputMethod* input_method = KeyboardOf(view);
  if (!input_method) {
    return false;
  }
  // A modifier key's own press already counts as held.
  const int flags = modifiers | ModifierFlagOf(key);
  ProcessKeyDown(input_method, key, flags, ime);
  if (ime && !ime->passes) {
    return true;
  }
  if (key.dom_key == ui::DomKey::ALT_GRAPH) {
    DispatchControlOfAltGraph(
        input_method, ui::EventType::kKeyPressed,
        (modifiers & ~ui::EF_ALTGR_DOWN) | ui::EF_CONTROL_DOWN);
  }
  DispatchKey(input_method, ui::KeyEvent(ui::EventType::kKeyPressed,
                                         key.key_code, key.dom_code, flags,
                                         key.dom_key, ui::EventTimeForNow()));
  // The platform's WM_CHAR: the typed characters, unless a shortcut.
  const bool shortcut = flags & (ui::EF_CONTROL_DOWN | ui::EF_ALT_DOWN);
  if (key.character && !shortcut) {
    for (const char16_t character : TypedBy(key, layout)) {
      InsertCharacter(input_method, key, flags, character);
    }
  }
  return true;
}

bool KeyUp(content::RenderWidgetHostView* view,
           const MappedKey& key,
           int modifiers,
           bool kept) {
  ui::InputMethod* input_method = KeyboardOf(view);
  if (!input_method) {
    return false;
  }
  ProcessKeyUp(input_method, key, modifiers & ~ModifierFlagOf(key));
  if (kept) {
    return true;
  }
  if (key.dom_key == ui::DomKey::ALT_GRAPH) {
    DispatchControlOfAltGraph(input_method, ui::EventType::kKeyReleased,
                              modifiers | ui::EF_ALTGR_DOWN);
  }
  DispatchKey(input_method,
              ui::KeyEvent(ui::EventType::kKeyReleased, key.key_code,
                           key.dom_code, modifiers & ~ModifierFlagOf(key),
                           key.dom_key, ui::EventTimeForNow()));
  return true;
}

bool PressKey(content::RenderWidgetHostView* view,
              std::string_view code,
              const core::KeyboardLayout& layout,
              int modifiers) {
  const std::optional<MappedKey> key = MapKey(code, layout, modifiers);
  return key && KeyDown(view, *key, modifiers, layout) &&
         KeyUp(view, *key, modifiers);
}

}  // namespace luzarix::input
