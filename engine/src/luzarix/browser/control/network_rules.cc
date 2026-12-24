// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/network_rules.h"

#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "chrome/browser/enterprise/network_header_injection/http_header_injection_service_factory.h"
#include "chrome/browser/profiles/profile.h"
#include "components/enterprise/network_header_injection/core/http_header_injection_service.h"
#include "luzarix/browser/hooks/request_rules.h"
#include "luzarix/core/network/request_rules.h"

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
  service->luzarix_rules().Set(std::move(*rules));
  std::move(reply).Run(base::DictValue().Set("count", count));
}

}  // namespace luzarix::control
