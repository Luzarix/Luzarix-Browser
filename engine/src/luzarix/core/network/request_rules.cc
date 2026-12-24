// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/network/request_rules.h"

#include <algorithm>
#include <cstddef>

namespace luzarix::core {

namespace {

bool IsTokenCharacter(char c) {
  const bool letter = (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z');
  const bool digit = c >= '0' && c <= '9';
  return letter || digit ||
         std::string_view("!#$%&'*+-.^_`|~").find(c) != std::string_view::npos;
}

}  // namespace

bool UrlMatches(std::string_view pattern, std::string_view url) {
  size_t in_pattern = 0;
  size_t in_url = 0;
  // Where to go on when the text after the last `*` does not fit: the `*` then
  // takes one more character.
  size_t star = std::string_view::npos;
  size_t taken = 0;
  while (in_url < url.size()) {
    if (in_pattern < pattern.size() && pattern[in_pattern] == '*') {
      star = in_pattern++;
      taken = in_url;
    } else if (in_pattern < pattern.size() &&
               pattern[in_pattern] == url[in_url]) {
      ++in_pattern;
      ++in_url;
    } else if (star != std::string_view::npos) {
      in_pattern = star + 1;
      in_url = ++taken;
    } else {
      return false;
    }
  }
  return pattern.find_first_not_of('*', in_pattern) == std::string_view::npos;
}

const RequestRule* FindRequestRule(const std::vector<RequestRule>& rules,
                                   std::string_view url) {
  const auto found =
      std::find_if(rules.begin(), rules.end(), [url](const RequestRule& rule) {
        return UrlMatches(rule.url_pattern, url);
      });
  return found == rules.end() ? nullptr : &*found;
}

bool IsValidHeader(std::string_view name, std::string_view value) {
  const std::string_view forbidden("\0\r\n", 3);
  return !name.empty() &&
         std::all_of(name.begin(), name.end(), IsTokenCharacter) &&
         value.find_first_of(forbidden) == std::string_view::npos;
}

}  // namespace luzarix::core
