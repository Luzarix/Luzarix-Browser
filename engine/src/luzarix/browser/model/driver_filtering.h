// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_DRIVER_FILTERING_H_
#define LUZARIX_BROWSER_MODEL_DRIVER_FILTERING_H_

#include "base/values.h"
#include "luzarix/core/device_model.h"

namespace luzarix::model {

// device.graphics_driver of |device| (ADR 0012), when it names one; false for
// a level no control panel has.
bool ReadGraphicsDriver(const base::DictValue& device, core::DeviceModel& out);

// Whether this host was started with the anisotropic filtering of |model|. A
// driver forces it on the whole program, so it is the host's from its start
// (ADR 0008): its GPU process reads it once.
bool HostFiltersLike(const core::DeviceModel& model);

// Gives the processes this host starts the filtering of |model|: development
// hosts, which read their model before their GPU process starts.
void SetHostFiltering(const core::DeviceModel& model);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_DRIVER_FILTERING_H_
