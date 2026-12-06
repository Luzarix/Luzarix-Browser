// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/startup.h"

#include "luzarix/browser/dev/dev_driver.h"

namespace luzarix {

void OnBrowserStarted() {
  dev::StartDevDriverIfAsked();
}

}  // namespace luzarix
