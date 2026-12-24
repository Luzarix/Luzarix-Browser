// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/pointer_events.h"

#include <cmath>

#include "base/containers/fixed_flat_map.h"
#include "base/values.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/input/native_input.h"
#include "ui/events/event_constants.h"
#include "ui/gfx/geometry/vector2d.h"

namespace luzarix::control {

namespace {

// Wheel units of Windows: 120 per notch; a notch scrolls 3 lines of ~33 px.
constexpr double kUnitsPerPixel = 1.2;
constexpr double kUnitsPerLine = 40.0;
constexpr double kUnitsPerPage = 360.0;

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

void MoveTo(content::WebContents& page,
            const gfx::Point& at,
            int keys,
            Pointer& pointer) {
  input::MouseMove(page.GetRenderWidgetHostView(), at, pointer.held, keys);
  pointer.page = page.GetWeakPtr();
  pointer.at = at;
}

// A pointer is where it presses and scrolls: the platform tells its way there
// before the button or the wheel.
void ComeTo(content::WebContents& page,
            const gfx::Point& at,
            int keys,
            Pointer& pointer) {
  if (pointer.page.get() != &page || pointer.at != at) {
    MoveTo(page, at, keys, pointer);
  }
}

}  // namespace

Pointer::Pointer() = default;
Pointer::~Pointer() = default;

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

gfx::Point PointOf(const base::DictValue& event) {
  return gfx::Point(
      static_cast<int>(std::lround(event.FindDouble("x").value_or(0))),
      static_cast<int>(std::lround(event.FindDouble("y").value_or(0))));
}

std::optional<std::string> PlayMouse(content::WebContents& page,
                                     const base::DictValue& event,
                                     Pointer& pointer) {
  const std::string* action = event.FindString("action");
  const std::string* name = event.FindString("button");
  const auto known = kButtons.find(name ? *name : "left");
  if (known == kButtons.end()) {
    return "unknown mouse button";
  }
  const auto [button, flag] = known->second;
  const int keys = ModifierFlags(event);
  const int count = event.FindInt("click_count").value_or(1);
  const gfx::Point at = PointOf(event);
  const std::string verb = action ? *action : "";
  if (verb == "move") {
    MoveTo(page, at, keys, pointer);
  } else if (verb == "down" || verb == "click") {
    ComeTo(page, at, keys, pointer);
    input::MousePress(page.GetRenderWidgetHostView(), at, button, count, keys);
    pointer.held |= flag;
  }
  if (verb == "up" || verb == "click") {
    ComeTo(page, at, keys, pointer);
    input::MouseRelease(page.GetRenderWidgetHostView(), at, button, count,
                        keys);
    pointer.held &= ~flag;
  } else if (verb != "move" && verb != "down") {
    return "unknown mouse action";
  }
  return std::nullopt;
}

std::optional<std::string> PlayWheel(content::WebContents& page,
                                     const base::DictValue& event,
                                     Pointer& pointer) {
  const std::string* mode = event.FindString("delta_mode");
  const double scale = !mode || *mode == "pixel" ? kUnitsPerPixel
                       : *mode == "line"         ? kUnitsPerLine
                                                 : kUnitsPerPage;
  const gfx::Vector2d delta(
      static_cast<int>(
          std::lround(event.FindDouble("delta_x").value_or(0) * scale)),
      static_cast<int>(
          std::lround(event.FindDouble("delta_y").value_or(0) * scale)));
  const int keys = ModifierFlags(event);
  ComeTo(page, PointOf(event), keys, pointer);
  input::Wheel(page.GetRenderWidgetHostView(), PointOf(event), delta, keys);
  return std::nullopt;
}

}  // namespace luzarix::control
