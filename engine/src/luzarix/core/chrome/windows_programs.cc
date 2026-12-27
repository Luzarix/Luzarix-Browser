// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/chrome/windows_programs.h"

#include <algorithm>
#include <array>

namespace luzarix::core {

namespace {

// Those of Windows 11 (build 26200) that have a name to ask with:
// AssocQueryString(ASSOCF_IS_PROTOCOL, ASSOCSTR_FRIENDLYAPPNAME).
constexpr std::array<std::string_view, 7> kSchemes = {
    "ms-actioncenter", "ms-availablenetworks", "ms-screenclip", "ms-search",
    "ms-settings",     "search",               "search-ms"};

}  // namespace

bool IsProgramOfWindows(std::string_view scheme) {
  return std::ranges::find(kSchemes, scheme) != kSchemes.end();
}

}  // namespace luzarix::core
