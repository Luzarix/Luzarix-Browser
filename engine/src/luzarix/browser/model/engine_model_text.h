// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_ENGINE_MODEL_TEXT_H_
#define LUZARIX_BROWSER_MODEL_ENGINE_MODEL_TEXT_H_

#include "base/values.h"
#include "luzarix/core/device_model.h"

namespace luzarix::model {

// The "text_rendering" member of the device (ADR 0010): font smoothing, the
// subpixel order and the ClearType tuner's contrast and gamma; absent leaves
// |out| drawing text as the host does.
void ReadTextRendering(const base::DictValue& device, core::DeviceModel& out);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_ENGINE_MODEL_TEXT_H_
