// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/fingerprint/automation/webdriver.h"

#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

bool HidesAutomation() {
  return ModelFor("automation_signals") != nullptr;
}

}  // namespace luzarix::fingerprint
