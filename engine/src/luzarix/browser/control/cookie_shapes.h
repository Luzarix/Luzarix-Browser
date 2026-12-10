// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_COOKIE_SHAPES_H_
#define LUZARIX_BROWSER_CONTROL_COOKIE_SHAPES_H_

#include "base/values.h"
#include "net/cookies/canonical_cookie.h"

namespace luzarix::control {

// Formats cookies as sorted `CookieShape` dictionaries without secret values.
base::ListValue FormatCookieShapes(const net::CookieList& cookies);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_COOKIE_SHAPES_H_
