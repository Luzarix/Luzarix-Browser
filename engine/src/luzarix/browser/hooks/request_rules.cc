// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/request_rules.h"

#include <utility>

#include "net/base/net_errors.h"
#include "url/gurl.h"

namespace luzarix::hooks {

RequestRules::RequestRules() = default;
RequestRules::~RequestRules() = default;

void RequestRules::Set(std::vector<core::RequestRule> rules) {
  rules_ = std::move(rules);
}

bool RequestRules::empty() const {
  return rules_.empty();
}

std::optional<RuledRequest> RequestRules::Apply(
    const GURL& url,
    const net::HttpRequestHeaders& headers) const {
  const core::RequestRule* rule = core::FindRequestRule(rules_, url.spec());
  if (!rule) {
    return std::nullopt;
  }
  RuledRequest out{.error = net::OK, .headers = headers};
  if (rule->block) {
    out.error = net::ERR_BLOCKED_BY_CLIENT;
    return out;
  }
  for (const auto& [name, value] : rule->headers) {
    if (value.empty()) {
      out.headers.RemoveHeader(name);
    } else {
      out.headers.SetHeader(name, value);
    }
  }
  return out;
}

}  // namespace luzarix::hooks
