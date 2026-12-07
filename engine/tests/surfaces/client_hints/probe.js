// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 2: navigator.userAgentData, low and high entropy (request headers are checked by the runner).

(self.LUZARIX_PROBES ||= {}).client_hints = async () => {
  const data = navigator.userAgentData;
  if (!data) {
    return null;
  }
  const high = await data.getHighEntropyValues([
    'architecture', 'bitness', 'formFactors', 'fullVersionList', 'model', 'platformVersion', 'uaFullVersion', 'wow64',
  ]);
  return {brands: data.brands, mobile: data.mobile, platform: data.platform, high};
};
