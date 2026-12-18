// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 9: the WebGPU adapter a page sees: its info, features and limits, in windows and workers.

(self.LUZARIX_PROBES ||= {}).webgpu = async () => {
  const adapter = self.navigator.gpu && await navigator.gpu.requestAdapter();
  if (!adapter) {
    return null;
  }
  const info = adapter.info;
  const limits = {};
  for (const name in adapter.limits) {
    if (typeof adapter.limits[name] === 'number') {
      limits[name] = adapter.limits[name];
    }
  }
  return {
    info: {vendor: info.vendor, architecture: info.architecture, device: info.device, description: info.description},
    features: [...adapter.features].sort(),
    limits,
  };
};
