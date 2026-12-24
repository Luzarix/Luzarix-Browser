// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_NETWORK_REQUEST_RULES_H_
#define LUZARIX_CORE_NETWORK_REQUEST_RULES_H_

#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace luzarix::core {

// A rule of `network.rules.set`: what happens to the requests whose address
// matches |url_pattern|.
struct RequestRule {
  // `*` stands for any text, also none; the rest is compared as it is.
  std::string url_pattern;
  // The request fails; |headers| are not looked at.
  bool block = false;
  // Request headers to set; an empty value removes the header.
  std::vector<std::pair<std::string, std::string>> headers;
};

// Whether the whole |url| matches |pattern|.
bool UrlMatches(std::string_view pattern, std::string_view url);

// The first of |rules| that |url| matches, or null.
const RequestRule* FindRequestRule(const std::vector<RequestRule>& rules,
                                   std::string_view url);

// Whether HTTP allows a header of this name and value (RFC 9110, 5.1 and 5.5).
bool IsValidHeader(std::string_view name, std::string_view value);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_NETWORK_REQUEST_RULES_H_
