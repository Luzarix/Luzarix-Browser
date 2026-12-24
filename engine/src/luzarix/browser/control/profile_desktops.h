// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PROFILE_DESKTOPS_H_
#define LUZARIX_BROWSER_CONTROL_PROFILE_DESKTOPS_H_

namespace luzarix::control {

// Gives the offscreen windows of each profile a desktop of their own (see
// window/window_activation.h), until StopProfileDesktops().
void StartProfileDesktops();
void StopProfileDesktops();

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PROFILE_DESKTOPS_H_
