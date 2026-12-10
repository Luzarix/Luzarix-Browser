// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 28: no automation trace — navigator.webdriver false, window.chrome as in Chrome, no CDP bindings.

(self.LUZARIX_PROBES ||= {}).automation_signals = async () => ({
  webdriver: navigator.webdriver,
  chrome_keys: self.chrome ? Object.keys(self.chrome).sort() : null,
  cdc_keys: Object.keys(self).filter((key) => /^cdc_|^\$cdc_|__driver|__selenium|__playwright|__puppeteer/.test(key)),
});
