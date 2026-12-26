// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_CHROME_WINDOWS_PROGRAMS_H_
#define LUZARIX_CORE_CHROME_WINDOWS_PROGRAMS_H_

#include <string_view>

namespace luzarix::core {

// Whether links of |scheme| ("ms-settings") open a program that is part of
// every Windows 11. Those of any other program tell what the owner of the
// computer installed: the same answer in every profile.
bool IsProgramOfWindows(std::string_view scheme);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_CHROME_WINDOWS_PROGRAMS_H_
