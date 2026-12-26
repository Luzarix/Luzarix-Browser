// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/chrome/feature_switches.h"

#include <set>

namespace luzarix::core {

namespace {

std::string_view Trimmed(std::string_view text) {
  const size_t begin = text.find_first_not_of(" \t");
  if (begin == std::string_view::npos) {
    return {};
  }
  return text.substr(begin, text.find_last_not_of(" \t") - begin + 1);
}

void AddNamed(std::string_view list, std::set<std::string, std::less<>>& named) {
  while (!list.empty()) {
    const size_t comma = list.find(',');
    const std::string_view feature = FeatureOfEntry(list.substr(0, comma));
    if (!feature.empty()) {
      named.emplace(feature);
    }
    list = comma == std::string_view::npos ? std::string_view()
                                           : list.substr(comma + 1);
  }
}

std::string Joined(const std::string& list,
                   const std::vector<std::string_view>& launched,
                   const std::set<std::string, std::less<>>& named) {
  std::string out = list;
  for (const std::string_view feature : launched) {
    if (named.contains(FeatureOfEntry(feature))) {
      continue;
    }
    if (!out.empty()) {
      out += ',';
    }
    out += feature;
  }
  return out;
}

}  // namespace

std::string_view FeatureOfEntry(std::string_view entry) {
  entry = Trimmed(entry);
  if (!entry.empty() && entry.front() == '*') {
    entry.remove_prefix(1);
  }
  return entry.substr(0, entry.find_first_of("<:"));
}

FeatureSwitches WithLaunches(const FeatureSwitches& switches,
                             const std::vector<std::string_view>& launched_on,
                             const std::vector<std::string_view>& launched_off) {
  std::set<std::string, std::less<>> named;
  AddNamed(switches.enable, named);
  AddNamed(switches.disable, named);
  return {Joined(switches.enable, launched_on, named),
          Joined(switches.disable, launched_off, named)};
}

}  // namespace luzarix::core
