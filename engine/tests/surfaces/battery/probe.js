// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 21: getBattery() of the model (windows only: workers have no navigator.getBattery).

(self.LUZARIX_PROBES ||= {}).battery = async () => {
  if (!self.navigator.getBattery) {
    return null;
  }
  const battery = await navigator.getBattery();
  const finite = (value) => (Number.isFinite(value) ? value : 'Infinity');
  return {charging: battery.charging, level: battery.level, charging_time: finite(battery.chargingTime),
    discharging_time: finite(battery.dischargingTime)};
};
