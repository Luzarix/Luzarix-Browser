// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/input/ime_input.h"

#include <tuple>

#include "luzarix/browser/input/window_focus.h"
#include "ui/aura/window_tree_host.h"
#include "ui/base/ime/composition_text.h"
#include "ui/base/ime/input_method.h"
#include "ui/base/ime/text_input_client.h"
#include "ui/events/event.h"
#include "ui/events/event_utils.h"
#include "ui/gfx/range/range.h"

namespace luzarix::input {

namespace {

// The key whose press the page saw as "Process" last.
ui::DomCode& ProcessedKey() {
  static ui::DomCode code = ui::DomCode::NONE;
  return code;
}

void DispatchProcess(ui::InputMethod* input_method,
                     ui::EventType type,
                     const MappedKey& key,
                     int flags) {
  ProcessedKey() =
      type == ui::EventType::kKeyPressed ? key.dom_code : ui::DomCode::NONE;
  ui::KeyEvent event(type, ui::VKEY_PROCESSKEY, key.dom_code, flags,
                     ui::DomKey::PROCESS, ui::EventTimeForNow());
  std::ignore = input_method->DispatchKeyEvent(&event);
}

bool HasComposition(ui::InputMethod* input_method) {
  const ui::TextInputClient* client = input_method->GetTextInputClient();
  return client && client->HasCompositionText();
}

void Compose(ui::TextInputClient* client, const std::u16string& text) {
  ui::CompositionText composition;
  composition.text = text;
  composition.selection = gfx::Range(text.size());
  client->SetCompositionText(composition);
}

void Commit(ui::TextInputClient* client, const std::u16string& text) {
  client->InsertText(
      text,
      ui::TextInputClient::InsertTextCursorBehavior::kMoveCursorAfterText);
}

// Text committed without a composition gets one first, as when the method
// starts and ends it within one key.
void Apply(ui::TextInputClient* client, const ImeStep& step) {
  if (step.commit) {
    if (!client->HasCompositionText()) {
      Compose(client, *step.commit);
    }
    Commit(client, *step.commit);
  }
  if (step.composition) {
    Compose(client, *step.composition);
  }
}

ui::TextInputClient* TextClientOf(content::RenderWidgetHostView* view) {
  aura::WindowTreeHost* host = KeyboardHost(view);
  return host ? host->GetInputMethod()->GetTextInputClient() : nullptr;
}

}  // namespace

void ProcessKeyDown(ui::InputMethod* input_method,
                    const MappedKey& key,
                    int flags,
                    const ImeStep* ime) {
  if (ime || HasComposition(input_method)) {
    DispatchProcess(input_method, ui::EventType::kKeyPressed, key, flags);
  }
  ui::TextInputClient* client = input_method->GetTextInputClient();
  if (ime && client) {
    Apply(client, *ime);
  }
}

void ProcessKeyUp(ui::InputMethod* input_method,
                  const MappedKey& key,
                  int flags) {
  if (ProcessedKey() == key.dom_code || HasComposition(input_method)) {
    DispatchProcess(input_method, ui::EventType::kKeyReleased, key, flags);
  }
}

void ComposeText(content::RenderWidgetHostView* view,
                 const std::u16string& text) {
  if (ui::TextInputClient* client = TextClientOf(view)) {
    Compose(client, text);
  }
}

void CommitText(content::RenderWidgetHostView* view,
                const std::u16string& text) {
  if (ui::TextInputClient* client = TextClientOf(view)) {
    Commit(client, text);
  }
}

}  // namespace luzarix::input
