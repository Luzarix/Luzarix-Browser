// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_COOKIE_SHAPES_H_
#define LUZARIX_BROWSER_CONTROL_COOKIE_SHAPES_H_

#include "base/values.h"
#include "net/cookies/canonical_cookie.h"
#include "net/cookies/cookie_constants.h"

namespace luzarix::control {

// lba/1 names of SameSite modes and cookie priorities (`no_restriction`,
// `lax`, `strict`, `unspecified`; `low`, `medium`, `high`).
const char* SameSiteLabel(net::CookieSameSite mode);
const char* PriorityLabel(net::CookiePriority prio);

// Formats cookies as sorted `CookieShape` dictionaries without secret values.
base::ListValue FormatCookieShapes(const net::CookieList& cookies);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_COOKIE_SHAPES_H_
