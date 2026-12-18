// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_AUTOMATION_WEBDRIVER_H_
#define LUZARIX_RENDERER_FINGERPRINT_AUTOMATION_WEBDRIVER_H_

namespace luzarix::fingerprint {

// True when a page must never learn that the profile is driven (row 28,
// `automation_signals`): navigator.webdriver stays false whatever switch or
// DevTools override would turn it on, as in Chrome that nobody drives.
// False without a model or with the surface left native.
bool HidesAutomation();

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_AUTOMATION_WEBDRIVER_H_
