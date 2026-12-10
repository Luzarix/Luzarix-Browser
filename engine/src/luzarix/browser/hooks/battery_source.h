// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_BATTERY_SOURCE_H_
#define LUZARIX_BROWSER_HOOKS_BATTERY_SOURCE_H_

#include <optional>

// getBattery() of the host's device model (row 21): the device service asks
// here (ungoogled-chromium already reports a desktop's fixed values; a model
// with a battery replaces them). //base only: //services/device depends on it.
namespace luzarix::hooks {

struct BatteryValues {
  bool charging = true;
  // 0.0 ... 1.0.
  double level = 1.0;
};

// Set once the host's first context is open; nothing for a desktop model.
void SetHostBattery(std::optional<BatteryValues> battery);

std::optional<BatteryValues> HostBattery();

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_BATTERY_SOURCE_H_
