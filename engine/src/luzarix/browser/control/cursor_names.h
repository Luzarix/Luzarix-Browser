// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CURSOR_NAMES_H_
#define LUZARIX_BROWSER_CONTROL_CURSOR_NAMES_H_

#include <string_view>

#include "ui/base/cursor/mojom/cursor_type.mojom-shared.h"

namespace luzarix::control {

// The CSS name of a cursor (`page.cursor`); `url` for a picture of the page's
// own.
std::string_view CursorName(ui::mojom::CursorType type);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CURSOR_NAMES_H_
