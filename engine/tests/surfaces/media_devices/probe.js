// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 15: navigator.mediaDevices.enumerateDevices() — how many devices of each kind a page sees (windows only:
// workers have no mediaDevices); before a permission Chrome lists at most one entry per kind, without labels.

(self.LUZARIX_PROBES ||= {}).media_devices = async () => {
  if (!self.navigator || !navigator.mediaDevices || !navigator.mediaDevices.enumerateDevices) {
    return null;
  }
  const devices = await navigator.mediaDevices.enumerateDevices();
  const counts = {audioinput: 0, videoinput: 0, audiooutput: 0};
  for (const device of devices) {
    counts[device.kind] = (counts[device.kind] || 0) + 1;
  }
  return {counts, labels: devices.some((device) => device.label !== '')};
};
