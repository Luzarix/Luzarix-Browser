// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/cookie_shapes.h"

#include <algorithm>
#include <climits>
#include <cstdint>
#include <utility>
#include <vector>

#include "base/json/json_writer.h"
#include "net/cookies/cookie_constants.h"
#include "net/cookies/cookie_partition_key.h"

namespace luzarix::control {

namespace {

const char* SameSiteLabel(net::CookieSameSite mode) {
  switch (mode) {
    case net::CookieSameSite::NO_RESTRICTION:
      return "no_restriction";
    case net::CookieSameSite::LAX_MODE:
      return "lax";
    case net::CookieSameSite::STRICT_MODE:
      return "strict";
    case net::CookieSameSite::UNSPECIFIED:
      return "unspecified";
  }
  return "unspecified";
}

const char* PriorityLabel(net::CookiePriority prio) {
  switch (prio) {
    case net::COOKIE_PRIORITY_LOW:
      return "low";
    case net::COOKIE_PRIORITY_HIGH:
      return "high";
    case net::COOKIE_PRIORITY_MEDIUM:
      return "medium";
  }
  return "medium";
}

}  // namespace

base::ListValue FormatCookieShapes(const net::CookieList& cookies) {
  std::vector<base::DictValue> items;
  items.reserve(cookies.size());
  for (const net::CanonicalCookie& c : cookies) {
    base::DictValue shape;
    shape.Set("domain", c.Domain());
    shape.Set("name", c.Name());
    shape.Set("path", c.Path());
    if (c.IsPartitioned()) {
      auto serialized = net::CookiePartitionKey::Serialize(c.PartitionKey());
      if (serialized.has_value()) {
        shape.Set("partition_key", serialized->TopLevelSite());
      }
    }
    shape.Set("session", !c.IsPersistent());
    if (c.IsPersistent()) {
      const int64_t secs =
          static_cast<int64_t>(c.ExpiryDate().InSecondsFSinceUnixEpoch());
      const int64_t minute = (secs / 60) * 60;
      shape.Set("expires_minute",
                static_cast<int>(std::clamp<int64_t>(minute, 0, INT_MAX)));
    }
    const int64_t created =
        static_cast<int64_t>(c.CreationDate().InSecondsFSinceUnixEpoch());
    shape.Set("created",
              static_cast<int>(std::clamp<int64_t>(created, 0, INT_MAX)));
    shape.Set("http_only", c.IsHttpOnly());
    shape.Set("secure", c.IsSecure());
    shape.Set("same_site", SameSiteLabel(c.SameSite()));
    shape.Set("priority", PriorityLabel(c.Priority()));
    items.push_back(std::move(shape));
  }
  std::ranges::sort(items, [](const base::DictValue& a,
                              const base::DictValue& b) {
    return base::WriteJson(a).value_or("") < base::WriteJson(b).value_or("");
  });
  base::ListValue out;
  for (base::DictValue& item : items) {
    out.Append(std::move(item));
  }
  return out;
}

}  // namespace luzarix::control
