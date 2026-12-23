// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_REQUEST_RULES_H_
#define LUZARIX_BROWSER_HOOKS_REQUEST_RULES_H_

#include <optional>
#include <vector>

#include "luzarix/core/network/request_rules.h"
#include "net/http/http_request_headers.h"

class GURL;

// The rules of `network.rules.set`. Chrome's own service for the headers an
// administrator adds (HttpHeaderInjectionService, one per profile) keeps them
// and asks them for every request that goes to the network, web sockets
// included. No dependency on content.
namespace luzarix::hooks {

// What a rule makes of a request: it fails with |error|, or goes out with
// |headers|.
struct RuledRequest {
  int error;
  net::HttpRequestHeaders headers;
};

class RequestRules {
 public:
  RequestRules();
  RequestRules(const RequestRules&) = delete;
  RequestRules& operator=(const RequestRules&) = delete;
  ~RequestRules();

  void Set(std::vector<core::RequestRule> rules);
  bool empty() const;

  // Nothing when no rule is about |url|.
  std::optional<RuledRequest> Apply(
      const GURL& url,
      const net::HttpRequestHeaders& headers) const;

 private:
  std::vector<core::RequestRule> rules_;
};

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_REQUEST_RULES_H_
