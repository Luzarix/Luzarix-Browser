// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/node_model.h"

#include <algorithm>
#include <array>
#include <string_view>

#include "base/strings/string_number_conversions.h"
#include "base/strings/string_util.h"
#include "luzarix/browser/tracer/node_state.h"
#include "luzarix/core/tracer/roles.h"

namespace luzarix::tracer {

namespace {

namespace proto = optimization_guide::proto;

// Roles whose accessible name is their text when nothing else names them.
constexpr std::array<std::string_view, 8> kNamedByText = {
    "link", "button", "heading", "menuitem", "tab", "option", "cell", "label"};

template <size_t N>
bool OneOf(const std::array<std::string_view, N>& list,
           std::string_view value) {
  return std::find(list.begin(), list.end(), value) != list.end();
}

base::DictValue Rect(const proto::BoundingRect& rect,
                     double dpr,
                     double dx,
                     double dy) {
  base::DictValue out;
  out.Set("x", rect.x() / dpr + dx);
  out.Set("y", rect.y() / dpr + dy);
  out.Set("width", rect.width() / dpr);
  out.Set("height", rect.height() / dpr);
  return out;
}

base::DictValue Geometry(const TreeNode& node, const NodeContext& context) {
  const proto::Geometry& geometry = node.attributes->geometry();
  const proto::BoundingRect& outer = geometry.outer_bounding_box();
  const proto::BoundingRect& visible = geometry.visible_bounding_box();
  const double area = static_cast<double>(outer.width()) * outer.height();
  const double shown = static_cast<double>(visible.width()) * visible.height();
  base::DictValue out;
  out.Set("viewport", Rect(outer, context.dpr, 0, 0));
  out.Set("page", Rect(outer, context.dpr, context.scroll_x, context.scroll_y));
  out.Set("visible_ratio", area > 0 ? std::clamp(shown / area, 0.0, 1.0) : 0.0);
  if (node.covered) {
    out.Set("occluded", true);
  }
  return out;
}

std::string Name(const TreeNode& node,
                 const mojom::NodeDetails* details,
                 const std::string& role,
                 const std::string* label) {
  if (!node.attributes->label().empty()) {
    return node.attributes->label();
  }
  if (label && !label->empty()) {
    return *label;
  }
  for (const char* attribute : {"aria-label", "alt", "title"}) {
    std::string value = DetailAttribute(details, attribute);
    if (!value.empty()) {
      return value;
    }
  }
  if (OneOf(kNamedByText, role) && !node.text.empty()) {
    return node.text;
  }
  return DetailAttribute(details, "placeholder");
}

std::string Role(const TreeNode& node, const mojom::NodeDetails* details) {
  std::string role = AriaRoleOf(*node.attributes);
  if (role.empty() || role == "generic") {
    const std::string implicit = core::ImplicitRole(
        details ? details->tag : "", DetailAttribute(details, "type"),
        !DetailAttribute(details, "href").empty());
    role = role.empty() || implicit != "generic" ? implicit : role;
  }
  return role;
}

base::ListValue Selectors(const mojom::NodeDetails& details) {
  base::ListValue out;
  for (const mojom::NodeSelectorPtr& selector : details.selectors) {
    base::DictValue item;
    item.Set("kind", selector->xpath ? "xpath" : "css");
    item.Set("value", selector->value);
    item.Set("unique", selector->unique);
    out.Append(std::move(item));
  }
  return out;
}

const char* ShadowName(mojom::ShadowKind kind) {
  return kind == mojom::ShadowKind::kOpen ? "open" : "closed";
}

void AddDetails(const mojom::NodeDetails& details, base::DictValue& out) {
  if (!details.tag.empty()) {
    out.Set("tag", details.tag);
  }
  if (!details.attributes.empty()) {
    base::DictValue attributes;
    for (const auto& [name, value] : details.attributes) {
      attributes.Set(name, value);
    }
    out.Set("attributes", std::move(attributes));
  }
  if (details.shadow != mojom::ShadowKind::kNone) {
    out.Set("shadow", ShadowName(details.shadow));
  }
  if (!details.selectors.empty()) {
    out.Set("selectors", Selectors(details));
  }
}

}  // namespace

std::string NodeRef(int frame, int dom_node_id) {
  return "f" + base::NumberToString(frame) + ":n" +
         base::NumberToString(dom_node_id);
}

base::DictValue NodeModel(const TreeNode& node,
                          const mojom::NodeDetails* details,
                          const NodeContext& context) {
  base::DictValue out;
  out.Set("ref", NodeRef(node.frame, node.dom_node_id));
  if (node.text_run) {
    out.Set("role", "text");
    out.Set("text", node.text);
    if (details && details->shadow != mojom::ShadowKind::kNone) {
      out.Set("shadow", ShadowName(details->shadow));
    }
    if (node.attributes->has_geometry()) {
      out.Set("geometry", Geometry(node, context));
    }
    return out;
  }
  const std::string role = Role(node, details);
  out.Set("role", role);
  const std::string name = Name(node, details, role, context.label);
  if (!name.empty()) {
    out.Set("name", name);
  }
  if (details) {
    AddDetails(*details, out);
  }
  // A form control's text is its value: reported as state only.
  if (!node.text.empty() && !node.attributes->has_form_control_data()) {
    out.Set("text", node.text);
  }
  base::DictValue state = NodeState(node, details, context.focused);
  if (!state.empty()) {
    out.Set("state", std::move(state));
  }
  if (node.attributes->has_geometry()) {
    out.Set("geometry", Geometry(node, context));
  }
  base::ListValue actions = NodeActions(*node.attributes, role);
  if (!actions.empty()) {
    out.Set("actions", std::move(actions));
  }
  return out;
}

}  // namespace luzarix::tracer
