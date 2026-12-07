// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 5: the time zone, by name and by its offsets in winter and summer.

(self.LUZARIX_PROBES ||= {}).timezone = async () => ({
  zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
  january: new Date(2026, 0, 15, 12).getTimezoneOffset(),
  july: new Date(2026, 6, 15, 12).getTimezoneOffset(),
  utc_noon: new Date(Date.UTC(2026, 0, 15, 12)).getHours(),
});
