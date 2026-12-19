// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_CHROME_FEATURE_SWITCHES_H_
#define LUZARIX_CORE_CHROME_FEATURE_SWITCHES_H_

#include <string>
#include <string_view>
#include <vector>

namespace luzarix::core {

// The values of Chrome's --enable-features and --disable-features switches.
struct FeatureSwitches {
  std::string enable;
  std::string disable;

  bool operator==(const FeatureSwitches&) const = default;
};

// The feature an entry of either switch names: "*Name<Trial.Group:p/v" is
// "Name".
std::string_view FeatureOfEntry(std::string_view entry);

// |switches| with the features Google launched to every Chrome of this
// version added (|launched_on| enabled, |launched_off| disabled), as a field
// trial would switch them; a feature either switch already names keeps the
// command line's state.
FeatureSwitches WithLaunches(const FeatureSwitches& switches,
                             const std::vector<std::string_view>& launched_on,
                             const std::vector<std::string_view>& launched_off);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_CHROME_FEATURE_SWITCHES_H_
