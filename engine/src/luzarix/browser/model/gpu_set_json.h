// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_GPU_SET_JSON_H_
#define LUZARIX_BROWSER_MODEL_GPU_SET_JSON_H_

#include "base/values.h"
#include "luzarix/core/device_model.h"

namespace luzarix::model {

// Reads the views of the expanded GPU set (the catalogue document of
// device.gpu, lb-catalog gpu_sets) into |out|: the WebGL 1 and 2 limits,
// extensions and precisions, and the WebGPU adapter. Limits the engine does
// not claim (core/gpu/webgl_parameters.h) and malformed entries are skipped;
// a document that only names its set leaves every view absent.
void ReadGpuSet(const base::DictValue& gpu, core::GpuModel& out);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_GPU_SET_JSON_H_
