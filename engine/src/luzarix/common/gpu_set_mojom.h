// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_COMMON_GPU_SET_MOJOM_H_
#define LUZARIX_COMMON_GPU_SET_MOJOM_H_

#include "luzarix/common/mojom/device_model.mojom.h"
#include "luzarix/core/device_model.h"

namespace luzarix {

// The GPU part of the device model and back (see device_model_mojom.h).
mojom::GpuModelPtr GpuToMojom(const core::GpuModel& gpu);
core::GpuModel GpuFromMojom(const mojom::GpuModel& gpu);

}  // namespace luzarix

#endif  // LUZARIX_COMMON_GPU_SET_MOJOM_H_
