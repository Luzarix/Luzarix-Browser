// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/dev/input_steps.h"

#include <string>

#include "base/logging.h"
#include "base/strings/utf_string_conversions.h"
#include "luzarix/browser/dev/shown_page.h"
#include "luzarix/browser/input/ime_input.h"
#include "luzarix/browser/input/key_input.h"
#include "luzarix/browser/input/native_input.h"
#include "ui/events/event_constants.h"
#include "ui/gfx/geometry/point_f.h"
#include "ui/gfx/geometry/vector2d.h"

namespace luzarix::dev {

namespace {

using input::MouseButton;

gfx::PointF PointOf(const base::ListValue* at) {
  return at && at->size() == 2
             ? gfx::PointF((*at)[0].GetInt(), (*at)[1].GetInt())
             : gfx::PointF();
}

MouseButton ButtonOf(const base::DictValue& step) {
  const std::string* name = step.FindString("button");
  if (name && *name == "right") {
    return MouseButton::kRight;
  }
  if (name && *name == "middle") {
    return MouseButton::kMiddle;
  }
  return MouseButton::kLeft;
}

int FlagOf(MouseButton button) {
  switch (button) {
    case MouseButton::kLeft:
      return ui::EF_LEFT_MOUSE_BUTTON;
    case MouseButton::kMiddle:
      return ui::EF_MIDDLE_MOUSE_BUTTON;
    case MouseButton::kRight:
      return ui::EF_RIGHT_MOUSE_BUTTON;
  }
}

void Mouse(content::RenderWidgetHostView* view,
           const std::string& action,
           const base::DictValue& step) {
  const gfx::PointF at = PointOf(step.FindList("at"));
  const MouseButton button = ButtonOf(step);
  const int clicks = step.FindInt("clicks").value_or(1);
  if (action == "down") {
    input::MousePress(view, at, button, clicks);
  } else if (action == "up") {
    input::MouseRelease(view, at, button, clicks);
  } else {
    input::MouseMove(
        view, at,
        step.FindBool("pressed").value_or(false) ? FlagOf(button) : 0);
  }
}

int ModifiersOf(const base::DictValue& step) {
  int modifiers = ui::EF_NONE;
  if (step.FindBool("shift").value_or(false)) {
    modifiers |= ui::EF_SHIFT_DOWN;
  }
  if (step.FindBool("ctrl").value_or(false)) {
    modifiers |= ui::EF_CONTROL_DOWN;
  }
  return modifiers;
}

}  // namespace

bool RunInputStep(const base::DictValue& step) {
  content::RenderWidgetHostView* view = ShownPageView();
  const bool input = step.contains("click") || step.contains("mouse") ||
                     step.contains("wheel") || step.contains("key") ||
                     step.contains("compose") || step.contains("commit");
  if (!input) {
    return false;
  }
  if (!view) {
    LOG(ERROR) << "luzarix dev driver: no page for input";
    return true;
  }
  if (const base::ListValue* at = step.FindList("click")) {
    const gfx::PointF point = PointOf(at);
    const int clicks = step.FindInt("clicks").value_or(1);
    input::MouseMove(view, point, 0);
    input::MousePress(view, point, ButtonOf(step), clicks);
    input::MouseRelease(view, point, ButtonOf(step), clicks);
  } else if (const std::string* action = step.FindString("mouse")) {
    Mouse(view, *action, step);
  } else if (const base::ListValue* delta = step.FindList("wheel")) {
    const gfx::PointF d = PointOf(delta);
    input::Wheel(view, PointOf(step.FindList("at")),
                 gfx::Vector2d(static_cast<int>(d.x()),
                               static_cast<int>(d.y())));
  } else if (const std::string* code = step.FindString("key")) {
    if (!input::PressKey(view, *code, core::AmericanLayout(),
                         ModifiersOf(step))) {
      LOG(ERROR) << "luzarix dev driver: unknown key " << *code;
    }
  } else if (const std::string* text = step.FindString("compose")) {
    input::ComposeText(view, base::UTF8ToUTF16(*text));
  } else if (const std::string* committed = step.FindString("commit")) {
    input::CommitText(view, base::UTF8ToUTF16(*committed));
  }
  return true;
}

}  // namespace luzarix::dev
