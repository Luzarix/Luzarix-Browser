// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/input_events.h"

#include <cmath>
#include <string>

#include "base/containers/fixed_flat_map.h"
#include "base/strings/string_util.h"
#include "base/strings/utf_string_conversions.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/input/ime_input.h"
#include "luzarix/browser/input/key_input.h"
#include "luzarix/browser/input/key_mapping.h"
#include "luzarix/browser/input/native_input.h"
#include "luzarix/browser/input/touch_input.h"
#include "ui/events/event_constants.h"
#include "ui/gfx/geometry/point.h"
#include "ui/gfx/geometry/vector2d.h"

namespace luzarix::control {

namespace {

// Wheel units of Windows: 120 per notch; a notch scrolls 3 lines of ~33 px.
constexpr double kUnitsPerPixel = 1.2;
constexpr double kUnitsPerLine = 40.0;
constexpr double kUnitsPerPage = 360.0;

// Half the width of a fingertip on the glass, in CSS pixels.
constexpr double kFingerRadius = 12.0;

constexpr auto kTouchActions =
    base::MakeFixedFlatMap<std::string_view, input::TouchAction>({
        {"cancel", input::TouchAction::kCancel},
        {"end", input::TouchAction::kEnd},
        {"move", input::TouchAction::kMove},
        {"start", input::TouchAction::kStart},
    });

struct Button {
  input::MouseButton button;
  int flag;
};

constexpr auto kButtons = base::MakeFixedFlatMap<std::string_view, Button>({
    {"back", {input::MouseButton::kBack, ui::EF_BACK_MOUSE_BUTTON}},
    {"forward", {input::MouseButton::kForward, ui::EF_FORWARD_MOUSE_BUTTON}},
    {"left", {input::MouseButton::kLeft, ui::EF_LEFT_MOUSE_BUTTON}},
    {"middle", {input::MouseButton::kMiddle, ui::EF_MIDDLE_MOUSE_BUTTON}},
    {"right", {input::MouseButton::kRight, ui::EF_RIGHT_MOUSE_BUTTON}},
});

int ModifierFlags(const base::DictValue& event) {
  int flags = ui::EF_NONE;
  if (const base::ListValue* list = event.FindList("modifiers")) {
    for (const base::Value& item : *list) {
      const std::string name = item.is_string() ? item.GetString() : "";
      flags |= name == "shift"       ? ui::EF_SHIFT_DOWN
               : name == "control"   ? ui::EF_CONTROL_DOWN
               : name == "alt"       ? ui::EF_ALT_DOWN
               : name == "alt_graph" ? ui::EF_ALTGR_DOWN
               : name == "meta"      ? ui::EF_COMMAND_DOWN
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
  const auto known = kButtons.find(name ? *name : "left");
  if (known == kButtons.end()) {
    return "unknown mouse button";
  }
  const auto [button, flag] = known->second;
  const int keys = ModifierFlags(event);
  const int count = event.FindInt("click_count").value_or(1);
  const gfx::Point at = At(event);
  const std::string verb = action ? *action : "";
  if (verb == "move") {
    input::MouseMove(view, at, held, keys);
  } else if (verb == "down" || verb == "click") {
    input::MousePress(view, at, button, count, keys);
    held |= flag;
  }
  if (verb == "up" || verb == "click") {
    input::MouseRelease(view, at, button, count, keys);
    held &= ~flag;
  } else if (verb != "move" && verb != "down") {
    return "unknown mouse action";
  }
  return std::nullopt;
}

std::optional<std::u16string> TextOf(const base::DictValue& dict,
                                     std::string_view name) {
  const std::string* text = dict.FindString(name);
  return text ? std::make_optional(base::UTF8ToUTF16(*text)) : std::nullopt;
}

std::optional<input::ImeStep> ImeStepOf(const base::DictValue& event) {
  const base::DictValue* ime = event.FindDict("ime");
  if (!ime) {
    return std::nullopt;
  }
  return input::ImeStep{.commit = TextOf(*ime, "commit"),
                        .composition = TextOf(*ime, "composition"),
                        .passes = ime->FindBool("passes").value_or(false)};
}

std::optional<std::string> PlayKey(content::RenderWidgetHostView* view,
                                   const base::DictValue& event,
                                   const core::KeyboardLayout& layout) {
  const std::string* code = event.FindString("code");
  const std::string* value = event.FindString("key");
  const std::string* action = event.FindString("action");
  const bool press = !action || *action == "press";
  const bool down = press || *action == "down";
  if (!down && *action != "up") {
    return "unknown key action";
  }
  int keys = ModifierFlags(event);
  const std::optional<input::MappedKey> key =
      code && value ? input::MapKeyTyping(*code, *value, layout, keys)
      : code        ? input::MapKey(*code, layout, keys)
      : value       ? input::MapKeyValue(*value, layout)
                    : std::nullopt;
  if (!key) {
    // A character no key gives is committed as an IME does, at the press.
    const std::u16string text = value ? base::UTF8ToUTF16(*value) : u"";
    if (code || text.empty() ||
        (text.size() > 1 && base::IsStringASCII(text))) {
      return "unknown key";
    }
    if (down) {
      input::CommitText(view, text);
    }
    return std::nullopt;
  }
  keys |= key->flags;
  const bool up = press || !down;
  const std::optional<input::ImeStep> ime = ImeStepOf(event);
  const bool kept = ime && !ime->passes;
  const bool played = (!down || input::KeyDown(view, *key, keys, layout,
                                               ime ? &*ime : nullptr)) &&
                      (!up || input::KeyUp(view, *key, keys, kept));
  return played ? std::nullopt
                : std::make_optional<std::string>("the page has no window");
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
  input::Wheel(view, At(event), delta, ModifierFlags(event));
  return std::nullopt;
}

input::TouchContact ContactOf(const base::DictValue& point) {
  input::TouchContact contact{
      .id = point.FindInt("id").value_or(0),
      .at = At(point),
      .radius = static_cast<float>(
          point.FindDouble("radius").value_or(kFingerRadius)),
      .force = static_cast<float>(point.FindDouble("force").value_or(0)),
  };
  const base::ListValue* tilt = point.FindList("tilt");
  if (tilt && tilt->size() == 2) {
    contact.tilt = input::PenTilt{.x = (*tilt)[0].GetIfDouble().value_or(0),
                                  .y = (*tilt)[1].GetIfDouble().value_or(0)};
  }
  return contact;
}

std::optional<std::string> PlayTouch(content::RenderWidgetHostView* view,
                                     const base::DictValue& event) {
  const std::string* name = event.FindString("action");
  const auto action = kTouchActions.find(name ? *name : "");
  const base::ListValue* points = event.FindList("points");
  if (action == kTouchActions.end() || !points || points->empty()) {
    return "a touch needs an action and points";
  }
  for (const base::Value& point : *points) {
    if (!point.is_dict() ||
        !input::Touch(view, action->second, ContactOf(point.GetDict()),
                      ModifierFlags(event))) {
      return "the page takes no touch";
    }
  }
  return std::nullopt;
}

}  // namespace

std::optional<std::string> PlayInputEvent(content::WebContents* contents,
                                          std::string_view kind,
                                          const base::DictValue& event,
                                          const core::KeyboardLayout& layout,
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
  if (kind == "touch") {
    return PlayTouch(view, event);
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
