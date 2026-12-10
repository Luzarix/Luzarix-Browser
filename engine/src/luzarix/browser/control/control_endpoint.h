// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CONTROL_ENDPOINT_H_
#define LUZARIX_BROWSER_CONTROL_CONTROL_ENDPOINT_H_

namespace luzarix::control {

// Reads and removes LUZARIX_BROWSER_CONTROL_CHANNEL and
// LUZARIX_BROWSER_CONTROL_TOKEN before any child process is started, and
// suppresses Chromium's unconfigured initial startup window.
void TakeControlEnvironment();

// Connects to the service's control channel once the UI thread is ready.
void StartControlEndpoint();

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CONTROL_ENDPOINT_H_
