// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/network_rules.h"

#include <optional>
#include <set>
#include <string>
#include <utility>
#include <vector>

#include "chrome/browser/enterprise/network_header_injection/http_header_injection_service_factory.h"
#include "chrome/browser/enterprise/network_header_injection/http_header_injection_utils.h"
#include "chrome/browser/profiles/profile.h"
#include "components/enterprise/network_header_injection/core/http_header_injection_service.h"
#include "content/public/browser/service_worker_context.h"
#include "content/public/browser/service_worker_running_info.h"
#include "content/public/browser/storage_partition.h"
#include "luzarix/browser/hooks/request_rules.h"
#include "luzarix/core/network/request_rules.h"
#include "services/network/public/mojom/network_context.mojom.h"
#include "third_party/blink/public/common/storage_key/storage_key.h"

namespace luzarix::control {

namespace {

// `block`, or {"set_headers": {name: value}}.
bool ReadAction(const base::Value* action, core::RequestRule& rule) {
  if (action && action->is_string()) {
    rule.block = action->GetString() == "block";
    return rule.block;
  }
  const base::DictValue* headers =
      action && action->is_dict() ? action->GetDict().FindDict("set_headers")
                                  : nullptr;
  if (!headers || headers->empty()) {
    return false;
  }
  for (const auto [name, value] : *headers) {
    if (!value.is_string() || !core::IsValidHeader(name, value.GetString())) {
      return false;
    }
    rule.headers.emplace_back(name, value.GetString());
  }
  return true;
}

std::optional<std::vector<core::RequestRule>> ReadRules(
    const base::ListValue* list) {
  if (!list) {
    return std::nullopt;
  }
  std::vector<core::RequestRule> rules;
  for (const base::Value& item : *list) {
    const base::DictValue* dict = item.GetIfDict();
    const std::string* pattern =
        dict ? dict->FindString("url_pattern") : nullptr;
    core::RequestRule rule;
    if (!pattern || pattern->empty() ||
        !ReadAction(dict->Find("action"), rule)) {
      return std::nullopt;
    }
    rule.url_pattern = *pattern;
    rules.push_back(std::move(rule));
  }
  return rules;
}

// Stops the service workers of web sites; an extension's one is not between a
// page and the network and may be in the middle of its own work.
void StopServiceWorkers(Profile& profile) {
  content::ServiceWorkerContext* workers =
      profile.GetDefaultStoragePartition()->GetServiceWorkerContext();
  std::set<blink::StorageKey> sites;
  for (const auto& [version, worker] :
       workers->GetRunningServiceWorkerInfos()) {
    if (worker.script_url.SchemeIsHTTPOrHTTPS()) {
      sites.insert(worker.key);
    }
  }
  for (const blink::StorageKey& site : sites) {
    workers->StopAllServiceWorkersForStorageKey(site);
  }
}

}  // namespace

bool IsNetworkRulesMethod(std::string_view method) {
  return method == "network.rules.set";
}

void DispatchNetworkRulesMethod(ContextRegistry& registry,
                                std::string_view method,
                                const base::DictValue& params,
                                RpcReplyCallback reply,
                                RpcErrorCallback fail) {
  const std::string* profile = params.FindString("profile");
  OpenContext* ctx = profile ? registry.Find(*profile) : nullptr;
  if (!ctx) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  std::optional<std::vector<core::RequestRule>> rules =
      ReadRules(params.FindList("rules"));
  if (!rules) {
    std::move(fail).Run("invalid_params",
                        "every rule needs a url_pattern and an action: block, "
                        "or set_headers with headers HTTP allows");
    return;
  }
  enterprise_custom_headers::HttpHeaderInjectionService* service =
      enterprise_custom_headers::HttpHeaderInjectionServiceFactory::
          GetForProfile(ctx->profile);
  if (!service) {
    std::move(fail).Run("not_supported", "the profile takes no rules");
    return;
  }
  const int count = static_cast<int>(rules->size());
  const bool first = count > 0 && !service->HasRules();
  service->luzarix_rules().Set(std::move(*rules));
  if (first) {
    StopServiceWorkers(*ctx->profile);
  }
  std::move(reply).Run(base::DictValue().Set("count", count));
}

mojo::PendingRemote<network::mojom::TrustedHeaderClient> RulesOfWorkerSocket(
    content::BrowserContext* context) {
  mojo::PendingRemote<network::mojom::TrustedHeaderClient> client;
  enterprise_custom_headers::MaybeCreateWebSocketHeaderClient(context, &client);
  return client;
}

}  // namespace luzarix::control
