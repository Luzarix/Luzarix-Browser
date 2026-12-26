// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 5: the time zone, by name and by its offsets in winter and summer, and the clock of a document: the
// `lastModified` of one without the header is this moment, read here as a time of `Date`'s zone (minutes apart).

const documentClock = () => {
  const [month, day, year, ...time] = document.implementation.createHTMLDocument("").lastModified.split(/[/ :]/).map(Number);
  return Math.round((new Date(year, month - 1, day, ...time) - Date.now()) / 60000);
};

(self.LUZARIX_PROBES ||= {}).timezone = async () => ({
  zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
  january: new Date(2026, 0, 15, 12).getTimezoneOffset(),
  july: new Date(2026, 6, 15, 12).getTimezoneOffset(),
  utc_noon: new Date(Date.UTC(2026, 0, 15, 12)).getHours(),
  document_clock: self.document ? documentClock() : 0,
});
