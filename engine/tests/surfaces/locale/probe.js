// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 6: the languages and the default locale of the model, in windows and workers.

(self.LUZARIX_PROBES ||= {}).locale = async () => ({
  language: navigator.language,
  languages: [...navigator.languages],
  intl: Intl.DateTimeFormat().resolvedOptions().locale,
  number: (1234567.891).toLocaleString(),
});
