// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/node_state.h"

#include <algorithm>
#include <array>
#include <string_view>

#include "base/strings/string_util.h"

namespace luzarix::tracer {

namespace {

namespace proto = optimization_guide::proto;

constexpr std::array<std::string_view, 9> kTextControls = {
    "input_text",     "input_email",  "input_search",
    "input_telephone", "input_url",   "input_number",
    "input_password", "text_area",    "content_editable"};

constexpr std::array<std::string_view, 10> kClickRoles = {
    "button", "link",   "checkbox", "radio",  "menuitem",
    "tab",    "option", "switch",   "combobox", "summary"};

template <size_t N>
bool OneOf(const std::array<std::string_view, N>& list, std::string_view value) {
  return std::find(list.begin(), list.end(), value) != list.end();
}

void AddControlState(const proto::FormControlData& control,
                     const std::string& type,
                     base::DictValue& state) {
  if (type == "input_checkbox" || type == "input_radio") {
    state.Set("checked", control.is_checked() ? "true" : "false");
  } else if (type == "input_password") {
    if (!control.field_value().empty()) {
      state.Set("value", "••••");
    }
  } else if (!control.field_value().empty()) {
    state.Set("value", control.field_value());
  }
  if (control.is_required()) {
    state.Set("required", true);
  }
  if (control.is_readonly()) {
    state.Set("readonly", true);
  }
}

}  // namespace

std::string DetailAttribute(const mojom::NodeDetails* details,
                            const std::string& name) {
  if (!details) {
    return "";
  }
  const auto found = details->attributes.find(name);
  return found == details->attributes.end() ? "" : found->second;
}

std::string ControlType(const proto::ContentAttributes& attributes) {
  if (!attributes.has_form_control_data()) {
    return "";
  }
  std::string name = base::ToLowerASCII(proto::FormControlType_Name(
      attributes.form_control_data().form_control_type()));
  constexpr std::string_view kPrefix = "form_control_type_";
  return name.starts_with(kPrefix) ? name.substr(kPrefix.size()) : name;
}

base::DictValue NodeState(const TreeNode& node,
                          const mojom::NodeDetails* details,
                          bool focused) {
  const proto::ContentAttributes& attributes = *node.attributes;
  base::DictValue state;
  if (attributes.has_form_control_data()) {
    AddControlState(attributes.form_control_data(), ControlType(attributes),
                    state);
  }
  if (attributes.interaction_info().is_disabled()) {
    state.Set("disabled", true);
  }
  if (attributes.interaction_info().is_editable()) {
    state.Set("editable", true);
  }
  if (focused) {
    state.Set("focused", true);
  }
  const std::string expanded = DetailAttribute(details, "aria-expanded");
  if (expanded == "true" || expanded == "false") {
    state.Set("expanded", expanded == "true");
  }
  if (DetailAttribute(details, "aria-selected") == "true") {
    state.Set("selected", true);
  }
  if (DetailAttribute(details, "aria-invalid") == "true") {
    state.Set("invalid", true);
  }
  if (DetailAttribute(details, "aria-checked") == "mixed") {
    state.Set("checked", "mixed");
  }
  return state;
}

base::ListValue NodeActions(const proto::ContentAttributes& attributes,
                            const std::string& role) {
  const proto::InteractionInfo& info = attributes.interaction_info();
  const std::string type = ControlType(attributes);
  base::ListValue out;
  // APC marks elements with click handlers; controls and links click by role.
  if (!info.is_disabled() && (info.is_clickable() || OneOf(kClickRoles, role))) {
    out.Append("click");
    out.Append("hover");
  }
  if (info.is_editable() || OneOf(kTextControls, type)) {
    out.Append("type");
  }
  if (type.starts_with("select_")) {
    out.Append("select");
  }
  if (type == "input_file") {
    out.Append("upload");
  }
  if (info.is_focusable()) {
    out.Append("focus");
  }
  if (info.has_scroller_info() &&
      (info.scroller_info().user_scrollable_horizontal() ||
       info.scroller_info().user_scrollable_vertical())) {
    out.Append("scroll");
  }
  return out;
}

}  // namespace luzarix::tracer
