// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/battery_source.h"

#include "base/no_destructor.h"
#include "base/synchronization/lock.h"

namespace luzarix::hooks {

namespace {

struct HostBatteryState {
  base::Lock lock;
  std::optional<BatteryValues> battery;
};

HostBatteryState& State() {
  static base::NoDestructor<HostBatteryState> state;
  return *state;
}

}  // namespace

void SetHostBattery(std::optional<BatteryValues> battery) {
  HostBatteryState& state = State();
  base::AutoLock guard(state.lock);
  state.battery = battery;
}

std::optional<BatteryValues> HostBattery() {
  HostBatteryState& state = State();
  base::AutoLock guard(state.lock);
  return state.battery;
}

}  // namespace luzarix::hooks
