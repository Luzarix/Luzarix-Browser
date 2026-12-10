// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/input_events.h"

#include <cmath>

#include "base/strings/utf_string_conversions.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/input/native_input.h"
#include "ui/events/event_constants.h"
#include "ui/gfx/geometry/point.h"
#include "ui/gfx/geometry/vector2d.h"

namespace luzarix::control {

namespace {

// Wheel units of Windows: 120 per notch; a notch scrolls 3 lines of ~33 px.
constexpr double kUnitsPerPixel = 1.2;
constexpr double kUnitsPerLine = 40.0;
constexpr double kUnitsPerPage = 360.0;

int ModifierFlags(const base::DictValue& event) {
  int flags = ui::EF_NONE;
  if (const base::ListValue* list = event.FindList("modifiers")) {
    for (const base::Value& item : *list) {
      const std::string name = item.is_string() ? item.GetString() : "";
      flags |= name == "shift"     ? ui::EF_SHIFT_DOWN
               : name == "control" ? ui::EF_CONTROL_DOWN
               : name == "alt"     ? ui::EF_ALT_DOWN
               : name == "meta"    ? ui::EF_COMMAND_DOWN
                                   : ui::EF_NONE;
    }
  }
  return flags;
}

gfx::Point At(const base::DictValue& event) {
  return gfx::Point(
      static_cast<int>(std::lround(event.FindDouble("x").value_or(0))),
      static_cast<int>(std::lround(event.FindDouble("y").value_or(0))));
}

std::optional<std::string> PlayMouse(content::RenderWidgetHostView* view,
                                     const base::DictValue& event,
                                     int& held) {
  const std::string* action = event.FindString("action");
  const std::string* name = event.FindString("button");
  const std::string button_name = name ? *name : "left";
  input::MouseButton button = input::MouseButton::kLeft;
  int flag = ui::EF_LEFT_MOUSE_BUTTON;
  if (button_name == "right") {
    button = input::MouseButton::kRight;
    flag = ui::EF_RIGHT_MOUSE_BUTTON;
  } else if (button_name == "middle") {
    button = input::MouseButton::kMiddle;
    flag = ui::EF_MIDDLE_MOUSE_BUTTON;
  } else if (button_name != "left") {
    return "mouse button " + button_name + " is not supported";
  }
  const int count = event.FindInt("click_count").value_or(1);
  const gfx::Point at = At(event);
  const std::string verb = action ? *action : "";
  if (verb == "move") {
    input::MouseMove(view, at, held);
  } else if (verb == "down" || verb == "click") {
    input::MousePress(view, at, button, count);
    held |= flag;
  }
  if (verb == "up" || verb == "click") {
    input::MouseRelease(view, at, button, count);
    held &= ~flag;
  } else if (verb != "move" && verb != "down") {
    return "unknown mouse action";
  }
  return std::nullopt;
}

std::optional<std::string> PlayKey(content::RenderWidgetHostView* view,
                                   const base::DictValue& event,
                                   std::string_view layout) {
  const std::string* action = event.FindString("action");
  const std::string* code = event.FindString("code");
  if (!action || *action != "press") {
    return "only key presses are played (action `press`)";
  }
  if (!code || !input::PressKey(view, *code, layout, ModifierFlags(event))) {
    return "unknown key code";
  }
  return std::nullopt;
}

std::optional<std::string> PlayWheel(content::RenderWidgetHostView* view,
                                     const base::DictValue& event) {
  const std::string* mode = event.FindString("delta_mode");
  const double scale = !mode || *mode == "pixel" ? kUnitsPerPixel
                       : *mode == "line"         ? kUnitsPerLine
                                                 : kUnitsPerPage;
  const gfx::Vector2d delta(
      static_cast<int>(
          std::lround(event.FindDouble("delta_x").value_or(0) * scale)),
      static_cast<int>(
          std::lround(event.FindDouble("delta_y").value_or(0) * scale)));
  input::Wheel(view, At(event), delta);
  return std::nullopt;
}

}  // namespace

std::optional<std::string> PlayInputEvent(content::WebContents* contents,
                                          std::string_view kind,
                                          const base::DictValue& event,
                                          std::string_view layout,
                                          int& held_buttons) {
  content::RenderWidgetHostView* view =
      contents ? contents->GetRenderWidgetHostView() : nullptr;
  if (!view) {
    return "the page has no view";
  }
  if (kind == "mouse") {
    return PlayMouse(view, event, held_buttons);
  }
  if (kind == "key") {
    return PlayKey(view, event, layout);
  }
  if (kind == "wheel") {
    return PlayWheel(view, event);
  }
  if (kind == "text") {
    const std::string* text = event.FindString("text");
    if (!text || text->empty()) {
      return "text is empty";
    }
    input::CommitText(view, base::UTF8ToUTF16(*text));
    return std::nullopt;
  }
  return "input of kind " + std::string(kind) + " is not supported";
}

}  // namespace luzarix::control
