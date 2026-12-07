// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_TRACER_ROLES_H_
#define LUZARIX_CORE_TRACER_ROLES_H_

#include <string>
#include <string_view>

namespace luzarix::core {

// The lbt/1 role (an ARIA role name) of a Chromium accessibility role written
// in snake case ("text_field", "check_box", "combo_box_select"); empty for a
// role without an ARIA counterpart ("none", "unknown").
std::string AriaRoleOfChromiumRole(std::string_view chromium_role);

// The implicit ARIA role of an HTML element by its lowercase tag, its type
// attribute and whether it has an href; "generic" when it has none.
std::string ImplicitRole(std::string_view tag,
                         std::string_view type,
                         bool has_href);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_TRACER_ROLES_H_
