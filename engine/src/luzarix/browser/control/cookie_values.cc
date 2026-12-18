// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/cookie_values.h"

#include <optional>
#include <string_view>
#include <utility>

#include "base/strings/strcat.h"
#include "base/strings/string_util.h"
#include "base/time/time.h"
#include "luzarix/browser/control/cookie_shapes.h"
#include "net/cookies/cookie_constants.h"
#include "net/cookies/cookie_inclusion_status.h"
#include "net/cookies/cookie_partition_key.h"

namespace luzarix::control {

namespace {

std::optional<net::CookieSameSite> SameSiteOf(std::string_view label) {
  for (net::CookieSameSite mode :
       {net::CookieSameSite::UNSPECIFIED, net::CookieSameSite::NO_RESTRICTION,
        net::CookieSameSite::LAX_MODE, net::CookieSameSite::STRICT_MODE}) {
    if (label == SameSiteLabel(mode)) {
      return mode;
    }
  }
  return std::nullopt;
}

std::optional<net::CookiePriority> PriorityOf(std::string_view label) {
  for (net::CookiePriority prio :
       {net::COOKIE_PRIORITY_LOW, net::COOKIE_PRIORITY_MEDIUM,
        net::COOKIE_PRIORITY_HIGH}) {
    if (label == PriorityLabel(prio)) {
      return prio;
    }
  }
  return std::nullopt;
}

base::Time TimeOf(const base::DictValue& value, std::string_view key) {
  const std::optional<double> secs = value.FindDouble(key);
  return secs ? base::Time::FromSecondsSinceUnixEpoch(*secs) : base::Time();
}

// The domain without its leading dot: the host a cookie is set for.
std::string_view HostOf(std::string_view domain) {
  return base::TrimString(domain, ".", base::TRIM_LEADING);
}

}  // namespace

CookieToSet::CookieToSet() = default;
CookieToSet::~CookieToSet() = default;
CookieToSet::CookieToSet(CookieToSet&&) = default;
CookieToSet& CookieToSet::operator=(CookieToSet&&) = default;

base::DictValue CookieValue(const net::CanonicalCookie& cookie) {
  base::DictValue out;
  out.Set("name", cookie.Name());
  out.Set("value", cookie.Value());
  out.Set("domain", cookie.Domain());
  out.Set("path", cookie.Path());
  if (cookie.IsPersistent()) {
    out.Set("expires", cookie.ExpiryDate().InSecondsFSinceUnixEpoch());
  }
  out.Set("http_only", cookie.IsHttpOnly());
  out.Set("secure", cookie.IsSecure());
  out.Set("same_site", SameSiteLabel(cookie.SameSite()));
  out.Set("priority", PriorityLabel(cookie.Priority()));
  if (cookie.IsPartitioned()) {
    auto serialized = net::CookiePartitionKey::Serialize(cookie.PartitionKey());
    if (serialized.has_value()) {
      out.Set("partition_key", serialized->TopLevelSite());
    }
  }
  out.Set("created", cookie.CreationDate().InSecondsFSinceUnixEpoch());
  if (!cookie.LastAccessDate().is_null()) {
    out.Set("last_access", cookie.LastAccessDate().InSecondsFSinceUnixEpoch());
  }
  return out;
}

CookieToSet CookieFromValue(const base::DictValue& value, std::string* error) {
  CookieToSet out;
  const std::string* name = value.FindString("name");
  const std::string* domain = value.FindString("domain");
  if (!name || !domain || HostOf(*domain).empty()) {
    *error = "a cookie needs a name and a domain";
    return out;
  }
  const std::string* text = value.FindString("value");
  const std::string* path_value = value.FindString("path");
  const std::string path = path_value ? *path_value : "/";
  const bool secure = value.FindBool("secure").value_or(false);
  const std::string* same_site_label = value.FindString("same_site");
  const std::string* priority_label = value.FindString("priority");
  const auto same_site = same_site_label ? SameSiteOf(*same_site_label)
                                         : net::CookieSameSite::UNSPECIFIED;
  const auto priority = priority_label ? PriorityOf(*priority_label)
                                       : net::COOKIE_PRIORITY_MEDIUM;
  if (!same_site || !priority) {
    *error = "unknown same_site or priority";
    return out;
  }
  std::optional<net::CookiePartitionKey> partition_key;
  if (const std::string* site = value.FindString("partition_key")) {
    auto key = net::CookiePartitionKey::FromUntrustedInput(
        *site, /*has_cross_site_ancestor=*/true);
    if (!key.has_value()) {
      *error = "partition_key: " + key.error();
      return out;
    }
    partition_key = std::move(*key);
  }
  out.url = GURL(base::StrCat({secure ? "https://" : "http://",
                               HostOf(*domain), path}));
  const base::Time created = TimeOf(value, "created");
  net::CookieInclusionStatus status;
  // A domain without a leading dot is a host cookie: no Domain attribute.
  out.cookie = net::CanonicalCookie::CreateSanitizedCookie(
      out.url, *name, text ? *text : "",
      base::StartsWith(*domain, ".") ? *domain : "", path,
      created.is_null() ? base::Time::Now() : created,
      TimeOf(value, "expires"), TimeOf(value, "last_access"), secure,
      value.FindBool("http_only").value_or(false), *same_site, *priority,
      std::move(partition_key), &status);
  if (!out.cookie) {
    *error = "not a valid cookie: " + status.GetDebugString();
  }
  return out;
}

bool CookieMatches(const net::CanonicalCookie& cookie,
                   const std::string* name,
                   const std::string* domain,
                   const std::string* path) {
  if (name && cookie.Name() != *name) {
    return false;
  }
  if (path && cookie.Path() != *path) {
    return false;
  }
  if (domain) {
    const std::string_view host = HostOf(*domain);
    if (HostOf(cookie.Domain()) != host && !cookie.IsDomainMatch(host)) {
      return false;
    }
  }
  return true;
}

}  // namespace luzarix::control
