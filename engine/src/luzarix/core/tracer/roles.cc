// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/tracer/roles.h"

#include <array>
#include <utility>

namespace luzarix::core {

namespace {

using Pair = std::pair<std::string_view, std::string_view>;

// Chromium roles whose ARIA name differs from the snake case name.
constexpr std::array<Pair, 22> kRenamed = {{
    {"text_field", "textbox"},
    {"text_field_with_combo_box", "combobox"},
    {"search_box", "searchbox"},
    {"check_box", "checkbox"},
    {"radio_button", "radio"},
    {"combo_box_select", "combobox"},
    {"combo_box_menu_button", "combobox"},
    {"combo_box_grouping", "combobox"},
    {"list_box", "listbox"},
    {"list_box_option", "option"},
    {"menu_item", "menuitem"},
    {"menu_item_check_box", "menuitemcheckbox"},
    {"menu_item_radio", "menuitemradio"},
    {"menu_list_option", "option"},
    {"menu_list_popup", "listbox"},
    {"menu_bar", "menubar"},
    {"spin_button", "spinbutton"},
    {"tab_list", "tablist"},
    {"tab_panel", "tabpanel"},
    {"image", "img"},
    {"static_text", "text"},
    {"generic_container", "generic"},
}};

constexpr std::array<std::string_view, 4> kWithout = {"none", "unknown",
                                                      "inline_text_box",
                                                      "line_break"};

// Input types whose implicit role is not "textbox".
constexpr std::array<Pair, 9> kInputRoles = {{
    {"checkbox", "checkbox"},
    {"radio", "radio"},
    {"range", "slider"},
    {"number", "spinbutton"},
    {"search", "searchbox"},
    {"button", "button"},
    {"submit", "button"},
    {"reset", "button"},
    {"image", "button"},
}};

constexpr std::array<Pair, 22> kTagRoles = {{
    {"button", "button"},   {"select", "combobox"},  {"textarea", "textbox"},
    {"img", "img"},         {"nav", "navigation"},   {"main", "main"},
    {"header", "banner"},   {"footer", "contentinfo"}, {"form", "form"},
    {"table", "table"},     {"ul", "list"},          {"ol", "list"},
    {"li", "listitem"},     {"h1", "heading"},       {"h2", "heading"},
    {"h3", "heading"},      {"h4", "heading"},       {"h5", "heading"},
    {"h6", "heading"},      {"dialog", "dialog"},    {"option", "option"},
    {"summary", "button"},
}};

}  // namespace

std::string AriaRoleOfChromiumRole(std::string_view chromium_role) {
  for (std::string_view without : kWithout) {
    if (chromium_role == without) {
      return "";
    }
  }
  for (const Pair& pair : kRenamed) {
    if (pair.first == chromium_role) {
      return std::string(pair.second);
    }
  }
  return std::string(chromium_role);
}

std::string ImplicitRole(std::string_view tag,
                         std::string_view type,
                         bool has_href) {
  if (tag == "a" || tag == "area") {
    return has_href ? "link" : "generic";
  }
  if (tag == "input") {
    for (const Pair& pair : kInputRoles) {
      if (pair.first == type) {
        return std::string(pair.second);
      }
    }
    return type == "hidden" ? "generic" : "textbox";
  }
  for (const Pair& pair : kTagRoles) {
    if (pair.first == tag) {
      return std::string(pair.second);
    }
  }
  return "generic";
}

}  // namespace luzarix::core
