// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_ENGINE_MODEL_SETS_H_
#define LUZARIX_BROWSER_MODEL_ENGINE_MODEL_SETS_H_

#include "base/values.h"
#include "luzarix/core/device_model.h"

namespace luzarix::model {

// Reads the expanded catalogue sets of an lbc/1 model and the devices they
// go with: `fonts` (the full family list, the user's own fonts included),
// `voices` (the voice set's catalogue document), `keyboard_keys` (that of the
// keyboard layout), `device.media_devices`.
// A member the model leaves out keeps the surface the host's.
void ReadCatalogueSets(const base::DictValue& model, core::DeviceModel& out);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_ENGINE_MODEL_SETS_H_
