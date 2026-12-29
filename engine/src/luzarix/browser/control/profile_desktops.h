// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PROFILE_DESKTOPS_H_
#define LUZARIX_BROWSER_CONTROL_PROFILE_DESKTOPS_H_

namespace luzarix::control {

// Gives the windows of each profile a desktop of their own (see
// core/window/top_windows.h), until StopProfileDesktops().
void StartProfileDesktops();
void StopProfileDesktops();

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PROFILE_DESKTOPS_H_
