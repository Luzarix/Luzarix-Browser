// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/chrome_launches.h"

#include <array>
#include <string>
#include <string_view>
#include <vector>

#include "base/base_switches.h"
#include "base/command_line.h"
#include "luzarix/core/chrome/feature_switches.h"
#include "luzarix/core/chrome/launches.h"

namespace luzarix::hooks {

namespace {

template <size_t N>
std::vector<std::string_view> Names(const std::array<const char*, N>& list) {
  return std::vector<std::string_view>(list.begin(), list.end());
}

void Replace(base::CommandLine& command_line,
             const char* name,
             const std::string& before,
             const std::string& after) {
  if (after == before) {
    return;
  }
  command_line.RemoveSwitch(name);
  command_line.AppendSwitchASCII(name, after);
}

}  // namespace

void AddChromeLaunches(base::CommandLine& command_line) {
  const core::FeatureSwitches before{
      command_line.GetSwitchValueASCII(switches::kEnableFeatures),
      command_line.GetSwitchValueASCII(switches::kDisableFeatures)};
  const core::FeatureSwitches after = core::WithLaunches(
      before, Names(core::kLaunchedOn), Names(core::kLaunchedOff));
  Replace(command_line, switches::kEnableFeatures, before.enable, after.enable);
  Replace(command_line, switches::kDisableFeatures, before.disable,
          after.disable);
}

}  // namespace luzarix::hooks
