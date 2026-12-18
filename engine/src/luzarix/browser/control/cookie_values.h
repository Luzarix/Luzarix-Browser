// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_COOKIE_VALUES_H_
#define LUZARIX_BROWSER_CONTROL_COOKIE_VALUES_H_

#include <memory>
#include <string>

#include "base/values.h"
#include "net/cookies/canonical_cookie.h"
#include "url/gurl.h"

namespace luzarix::control {

// A cookie as lba/1 `Cookie` ({name, value, domain, path, expires?, http_only,
// secure, same_site, priority, partition_key?, created?, last_access?}; times
// in seconds since the Unix epoch).
base::DictValue CookieValue(const net::CanonicalCookie& cookie);

// A cookie to store from an lba/1 `Cookie`, with the URL it is set for (the
// scheme follows `secure`); null with |error| set when it is not a valid
// cookie.
struct CookieToSet {
  CookieToSet();
  ~CookieToSet();
  CookieToSet(CookieToSet&&);
  CookieToSet& operator=(CookieToSet&&);

  std::unique_ptr<net::CanonicalCookie> cookie;
  GURL url;
};
CookieToSet CookieFromValue(const base::DictValue& value, std::string* error);

// Whether |cookie| matches the filters of `cookies.get` / `cookies.delete`:
// a cookie name, a domain (the cookie's own or a host it is sent to) and a
// path; null filters match every cookie.
bool CookieMatches(const net::CanonicalCookie& cookie,
                   const std::string* name,
                   const std::string* domain,
                   const std::string* path);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_COOKIE_VALUES_H_
