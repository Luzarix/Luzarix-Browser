// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/input_events.h"

#include <string>

#include "base/containers/fixed_flat_map.h"
#include "base/strings/string_util.h"
#include "base/strings/utf_string_conversions.h"
#include "content/public/browser/render_widget_host_view.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/pointer_events.h"
#include "luzarix/browser/input/ime_input.h"
#include "luzarix/browser/input/key_input.h"
#include "luzarix/browser/input/key_mapping.h"
#include "luzarix/browser/input/touch_input.h"
#include "ui/events/event_constants.h"
#include "ui/gfx/geometry/point.h"

namespace luzarix::control {

namespace {

// Half the width of a fingertip on the glass, in CSS pixels.
constexpr double kFingerRadius = 12.0;

constexpr auto kTouchActions =
    base::MakeFixedFlatMap<std::string_view, input::TouchAction>({
        {"cancel", input::TouchAction::kCancel},
        {"end", input::TouchAction::kEnd},
        {"move", input::TouchAction::kMove},
        {"start", input::TouchAction::kStart},
    });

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

input::TouchContact ContactOf(const base::DictValue& point) {
  input::TouchContact contact{
      .id = point.FindInt("id").value_or(0),
      .at = PointOf(point),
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
                                          Pointer& pointer) {
  content::RenderWidgetHostView* view =
      contents ? contents->GetRenderWidgetHostView() : nullptr;
  if (!view) {
    return "the page has no view";
  }
  if (kind == "mouse") {
    return PlayMouse(*contents, event, pointer);
  }
  if (kind == "key") {
    return PlayKey(view, event, layout);
  }
  if (kind == "wheel") {
    return PlayWheel(*contents, event, pointer);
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
