// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/storage_clear.h"

#include <cstdint>
#include <memory>
#include <set>
#include <string>
#include <utility>
#include <vector>

#include "base/memory/raw_ptr.h"
#include "base/time/time.h"
#include "chrome/browser/browsing_data/chrome_browsing_data_remover_constants.h"
#include "chrome/browser/profiles/profile.h"
#include "content/public/browser/browsing_data_filter_builder.h"
#include "content/public/browser/browsing_data_remover.h"
#include "net/base/registry_controlled_domains/registry_controlled_domain.h"
#include "url/gurl.h"
#include "url/origin.h"

namespace luzarix::control {

namespace {

using Remover = content::BrowsingDataRemover;
using FilterBuilder = content::BrowsingDataFilterBuilder;

// A kind of `storage.clear`, its remover data type, and whether a filter by
// origins applies to it by the origins' registrable domains.
struct Kind {
  const char* name;
  uint64_t mask;
  bool by_domain;
};

constexpr Kind kKinds[] = {
    {"cookies", Remover::DATA_TYPE_COOKIES, true},
    {"local_storage", Remover::DATA_TYPE_LOCAL_STORAGE, false},
    {"session_storage", Remover::DATA_TYPE_LOCAL_STORAGE, false},
    {"indexed_db", Remover::DATA_TYPE_INDEXED_DB, false},
    {"cache_storage", Remover::DATA_TYPE_CACHE_STORAGE, false},
    {"service_workers", Remover::DATA_TYPE_SERVICE_WORKERS, false},
    {"file_systems", Remover::DATA_TYPE_FILE_SYSTEMS, false},
    {"http_cache", Remover::DATA_TYPE_CACHE, true},
    {"history", chrome_browsing_data_remover::DATA_TYPE_HISTORY, true},
};

constexpr uint64_t kWebOrigins =
    Remover::ORIGIN_TYPE_UNPROTECTED_WEB | Remover::ORIGIN_TYPE_PROTECTED_WEB;

// One `storage.clear`: one or two removals; answers after the last and
// deletes itself. The remover tells only registered observers that a task is
// done, so the task registers itself for its lifetime.
class ClearTask : public Remover::Observer {
 public:
  ClearTask(Remover* remover,
            RpcReplyCallback reply,
            RpcErrorCallback fail,
            size_t kinds,
            int removals)
      : remover_(remover),
        reply_(std::move(reply)),
        fail_(std::move(fail)),
        kinds_(kinds),
        pending_(removals) {
    remover_->AddObserver(this);
  }

  void OnBrowsingDataRemoverDone(uint64_t failed_data_types) override {
    failed_ |= failed_data_types;
    if (--pending_ > 0) {
      return;
    }
    remover_->RemoveObserver(this);
    if (failed_) {
      std::move(fail_).Run("internal_error",
                           "Chrome could not clear some of the data");
    } else {
      base::DictValue result;
      result.Set("count", static_cast<int>(kinds_));
      std::move(reply_).Run(std::move(result));
    }
    delete this;
  }

 private:
  ~ClearTask() override = default;

  raw_ptr<Remover> remover_;
  RpcReplyCallback reply_;
  RpcErrorCallback fail_;
  size_t kinds_;
  int pending_;
  uint64_t failed_ = 0;
};

const Kind* KindOf(const std::string& name) {
  for (const Kind& kind : kKinds) {
    if (name == kind.name) {
      return &kind;
    }
  }
  return nullptr;
}

}  // namespace

void ClearStorage(Profile* profile,
                  const base::DictValue& params,
                  RpcReplyCallback reply,
                  RpcErrorCallback fail) {
  const base::ListValue* types = params.FindList("types");
  if (!types || types->empty()) {
    std::move(fail).Run("invalid_params", "types are required");
    return;
  }
  uint64_t by_origin = 0;
  uint64_t by_domain = 0;
  std::set<std::string> kinds;
  for (const base::Value& type : *types) {
    const Kind* kind = type.is_string() ? KindOf(type.GetString()) : nullptr;
    if (!kind) {
      std::move(fail).Run("invalid_params", "unknown storage type");
      return;
    }
    kinds.insert(kind->name);
    (kind->by_domain ? by_domain : by_origin) |= kind->mask;
  }
  std::vector<url::Origin> origins;
  std::set<std::string> domains;
  if (const base::ListValue* list = params.FindList("origins")) {
    for (const base::Value& text : *list) {
      const GURL url(text.is_string() ? text.GetString() : std::string());
      if (!url.is_valid() || !url.SchemeIsHTTPOrHTTPS()) {
        std::move(fail).Run("invalid_params", "not a web origin");
        return;
      }
      origins.push_back(url::Origin::Create(url));
      std::string domain = net::registry_controlled_domains::GetDomainAndRegistry(
          origins.back(),
          net::registry_controlled_domains::INCLUDE_PRIVATE_REGISTRIES);
      domains.insert(domain.empty() ? origins.back().host() : domain);
    }
  }
  Remover* remover = profile->GetBrowsingDataRemover();
  if (origins.empty()) {
    remover->RemoveAndReply(
        base::Time(), base::Time::Max(), by_origin | by_domain, kWebOrigins,
        new ClearTask(remover, std::move(reply), std::move(fail), kinds.size(),
                      1));
    return;
  }
  auto* task = new ClearTask(remover, std::move(reply), std::move(fail),
                             kinds.size(),
                             (by_origin ? 1 : 0) + (by_domain ? 1 : 0));
  if (by_origin) {
    std::unique_ptr<FilterBuilder> filter =
        FilterBuilder::Create(FilterBuilder::Mode::kDelete);
    for (const url::Origin& origin : origins) {
      filter->AddOrigin(origin);
    }
    remover->RemoveWithFilterAndReply(base::Time(), base::Time::Max(),
                                      by_origin, kWebOrigins,
                                      std::move(filter), task);
  }
  if (by_domain) {
    std::unique_ptr<FilterBuilder> filter =
        FilterBuilder::Create(FilterBuilder::Mode::kDelete);
    for (const std::string& domain : domains) {
      filter->AddRegisterableDomain(domain);
    }
    remover->RemoveWithFilterAndReply(base::Time(), base::Time::Max(),
                                      by_domain, kWebOrigins,
                                      std::move(filter), task);
  }
}

}  // namespace luzarix::control
