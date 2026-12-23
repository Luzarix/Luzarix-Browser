// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_COMMON_DEVICE_MODEL_MOJOM_H_
#define LUZARIX_COMMON_DEVICE_MODEL_MOJOM_H_

#include <optional>

#include "luzarix/common/mojom/device_model.mojom.h"
#include "luzarix/core/device_model.h"

namespace luzarix {

// The renderer's part of |model| (never the seed).
mojom::DeviceModelPtr ToMojom(const core::DeviceModel& model);

// Back to the core struct; nullopt when |model| is malformed.
std::optional<core::DeviceModel> FromMojom(const mojom::DeviceModel& model);

}  // namespace luzarix

#endif  // LUZARIX_COMMON_DEVICE_MODEL_MOJOM_H_
