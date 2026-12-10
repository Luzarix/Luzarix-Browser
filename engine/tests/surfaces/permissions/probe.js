// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 26: default permission states are Chrome's own (native; the runner compares with the run without a model).

(self.LUZARIX_PROBES ||= {}).permissions = async () => {
  if (!self.navigator.permissions) {
    return null;
  }
  const names = ['geolocation', 'notifications', 'camera', 'microphone', 'clipboard-read', 'persistent-storage',
    'midi', 'background-sync', 'local-fonts'];
  const states = {};
  for (const name of names) {
    try {
      states[name] = (await navigator.permissions.query({name})).state;
    } catch (error) {
      states[name] = 'error: ' + error.name;
    }
  }
  return states;
};
