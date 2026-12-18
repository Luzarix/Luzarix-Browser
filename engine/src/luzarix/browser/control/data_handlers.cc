// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/data_handlers.h"

#include <algorithm>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "base/barrier_callback.h"
#include "base/functional/bind.h"
#include "base/logging.h"
#include "chrome/browser/profiles/profile.h"
#include "content/public/browser/storage_partition.h"
#include "luzarix/browser/control/cookie_values.h"
#include "luzarix/browser/control/storage_clear.h"
#include "net/cookies/cookie_access_result.h"
#include "net/cookies/cookie_options.h"
#include "services/network/public/mojom/cookie_manager.mojom.h"
#include "url/gurl.h"

namespace luzarix::control {

namespace {

// What `cookies.get` and `cookies.delete` keep of the context's cookies.
struct CookieFilter {
  std::optional<std::string> name;
  std::optional<std::string> domain;
  std::optional<std::string> path;
  std::vector<GURL> urls;

  bool Matches(const net::CanonicalCookie& cookie) const {
    if (!CookieMatches(cookie, name ? &*name : nullptr,
                       domain ? &*domain : nullptr, path ? &*path : nullptr)) {
      return false;
    }
    if (urls.empty()) {
      return true;
    }
    for (const GURL& url : urls) {
      if (cookie.IsDomainMatch(url.host()) && cookie.IsOnPath(url.path())) {
        return true;
      }
    }
    return false;
  }
};

std::optional<std::string> Copy(const std::string* text) {
  return text ? std::optional<std::string>(*text) : std::nullopt;
}

CookieFilter FilterOf(const base::DictValue& params) {
  CookieFilter filter;
  filter.name = Copy(params.FindString("name"));
  filter.domain = Copy(params.FindString("domain"));
  filter.path = Copy(params.FindString("path"));
  if (const base::ListValue* urls = params.FindList("urls")) {
    for (const base::Value& url : *urls) {
      if (url.is_string()) {
        filter.urls.emplace_back(url.GetString());
      }
    }
  }
  return filter;
}

base::DictValue CountResult(size_t count) {
  base::DictValue result;
  result.Set("count", static_cast<int>(count));
  return result;
}

void ReplyCount(RpcReplyCallback reply, const std::vector<bool>& done) {
  std::move(reply).Run(
      CountResult(static_cast<size_t>(std::ranges::count(done, true))));
}

// The manager outlives the call: a CookieManager answers only while its
// storage partition, and so its profile, lives.
void OnCookies(network::mojom::CookieManager* manager,
               bool remove,
               CookieFilter filter,
               RpcReplyCallback reply,
               const net::CookieList& all) {
  net::CookieList picked;
  for (const net::CanonicalCookie& cookie : all) {
    if (filter.Matches(cookie)) {
      picked.push_back(cookie);
    }
  }
  if (!remove) {
    base::ListValue cookies;
    for (const net::CanonicalCookie& cookie : picked) {
      cookies.Append(CookieValue(cookie));
    }
    base::DictValue result;
    result.Set("cookies", std::move(cookies));
    std::move(reply).Run(std::move(result));
    return;
  }
  if (picked.empty()) {
    std::move(reply).Run(CountResult(0));
    return;
  }
  auto barrier = base::BarrierCallback<bool>(
      picked.size(), base::BindOnce(&ReplyCount, std::move(reply)));
  for (const net::CanonicalCookie& cookie : picked) {
    manager->DeleteCanonicalCookie(cookie, barrier);
  }
}

void SetCookies(network::mojom::CookieManager* manager,
                const base::DictValue& params,
                RpcReplyCallback reply,
                RpcErrorCallback fail) {
  const base::ListValue* list = params.FindList("cookies");
  if (!list || list->empty()) {
    std::move(fail).Run("invalid_params", "cookies are required");
    return;
  }
  std::vector<CookieToSet> cookies;
  for (const base::Value& item : *list) {
    std::string error;
    CookieToSet cookie = item.is_dict() ? CookieFromValue(item.GetDict(), &error)
                                        : CookieToSet();
    if (cookie.cookie) {
      cookies.push_back(std::move(cookie));
    } else {
      LOG(WARNING) << "cookies.set: a cookie left out: " << error;
    }
  }
  if (cookies.empty()) {
    std::move(reply).Run(CountResult(0));
    return;
  }
  auto barrier = base::BarrierCallback<bool>(
      cookies.size(), base::BindOnce(&ReplyCount, std::move(reply)));
  for (CookieToSet& cookie : cookies) {
    manager->SetCanonicalCookie(
        *cookie.cookie, cookie.url, net::CookieOptions::MakeAllInclusive(),
        base::BindOnce(
            [](base::RepeatingCallback<void(bool)> done,
               net::CookieAccessResult result) {
              done.Run(result.status.IsInclude());
            },
            barrier));
  }
}

}  // namespace

bool IsDataMethod(std::string_view method) {
  return method == "cookies.get" || method == "cookies.set" ||
         method == "cookies.delete" || method == "storage.clear";
}

void DispatchDataMethod(ContextRegistry& registry,
                        std::string_view method,
                        const base::DictValue& params,
                        RpcReplyCallback reply,
                        RpcErrorCallback fail) {
  const std::string* profile_id = params.FindString("profile");
  OpenContext* ctx = profile_id ? registry.Find(*profile_id) : nullptr;
  if (!ctx || !ctx->profile) {
    std::move(fail).Run("not_found", "no such context");
    return;
  }
  if (method == "storage.clear") {
    ClearStorage(ctx->profile, params, std::move(reply), std::move(fail));
    return;
  }
  network::mojom::CookieManager* manager =
      ctx->profile->GetDefaultStoragePartition()
          ->GetCookieManagerForBrowserProcess();
  if (method == "cookies.set") {
    SetCookies(manager, params, std::move(reply), std::move(fail));
    return;
  }
  manager->GetAllCookies(base::BindOnce(&OnCookies, base::Unretained(manager),
                                        method == "cookies.delete",
                                        FilterOf(params), std::move(reply)));
}

}  // namespace luzarix::control
