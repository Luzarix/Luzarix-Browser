// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_MODEL_LOCATION_H_
#define LUZARIX_BROWSER_MODEL_MODEL_LOCATION_H_

#include <memory>
#include <optional>

#include "luzarix/core/device_model.h"

namespace device {
class LocationProvider;
}

namespace luzarix::model {

// The host's position (row 7): an isolated host serves one context, so the
// first context's model position is the device's. Set at `contexts.open`;
// `std::nullopt` there means geolocation is blocked. Any thread.
void SetHostPosition(std::optional<core::GeoModel> position);

// A provider that reports the host's position, or "position unavailable"
// when the model blocks geolocation; null before any context was opened over
// lbc/1, so Chrome keeps its own providers in development runs.
std::unique_ptr<device::LocationProvider> MakeModelLocationProvider();

// The system lets the browser use the location, whatever the settings of this
// PC say: a page would read "prompt" for a site that has the permission, and
// Chrome would open the system's settings on the screen. Call before Chrome
// installs its own reader of these settings (`PreProfileInit`).
void AllowSystemLocation();

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_MODEL_LOCATION_H_
