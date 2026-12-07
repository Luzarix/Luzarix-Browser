// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 1: the user agent string and the navigator values made from it.

(self.LUZARIX_PROBES ||= {}).user_agent = async () => ({
  user_agent: navigator.userAgent,
  app_version: navigator.appVersion,
  platform: navigator.platform,
  vendor: navigator.vendor === undefined ? null : navigator.vendor,
});
