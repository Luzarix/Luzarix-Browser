// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/fingerprint/identity/hardware.h"

#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

std::optional<unsigned> HardwareConcurrency() {
  const core::DeviceModel* model = ModelFor("hardware");
  if (!model) {
    return std::nullopt;
  }
  return static_cast<unsigned>(core::NavigatorHardwareConcurrency(*model));
}

std::optional<float> DeviceMemory() {
  const core::DeviceModel* model = ModelFor("hardware");
  if (!model || model->memory_gb <= 0) {
    return std::nullopt;
  }
  return static_cast<float>(core::NavigatorDeviceMemory(model->memory_gb));
}

}  // namespace luzarix::fingerprint
