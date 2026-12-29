// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 20: the storage quota of the model's disk, in windows and workers.

(self.LUZARIX_PROBES ||= {}).storage_quota = async () => {
  if (!self.navigator.storage || !navigator.storage.estimate) {
    return null;
  }
  const {quota, usage} = await navigator.storage.estimate();
  // What a site has stored so far depends on the moment, and Chrome adds it to the quota.
  return {quota, usage, free: quota - usage};
};
