// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 3: hardware values.

(self.LUZARIX_PROBES ||= {}).hardware = async () => ({
  hardware_concurrency: navigator.hardwareConcurrency,
  device_memory: navigator.deviceMemory === undefined ? null : navigator.deviceMemory,
  js_heap_size_limit: self.performance && performance.memory ? performance.memory.jsHeapSizeLimit : null,
});
