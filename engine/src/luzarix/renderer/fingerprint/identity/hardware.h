// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_IDENTITY_HARDWARE_H_
#define LUZARIX_RENDERER_FINGERPRINT_IDENTITY_HARDWARE_H_

#include <optional>

namespace luzarix::fingerprint {

// navigator.hardwareConcurrency of the model (row 3), in windows and workers;
// nullopt leaves Chrome's own.
std::optional<unsigned> HardwareConcurrency();

// navigator.deviceMemory of the model (row 3), in windows and workers;
// nullopt leaves Chrome's own.
std::optional<float> DeviceMemory();

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_IDENTITY_HARDWARE_H_
