// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_LOCATION_SOURCE_H_
#define LUZARIX_BROWSER_HOOKS_LOCATION_SOURCE_H_

#include <memory>

namespace device {
class LocationProvider;
}

// The Geolocation API's position comes from the device model (row 7):
// content's default OverrideSystemLocationProvider() asks here; a provider
// returned takes the place of the system's (and of the network provider).
// No dependency on content.
namespace luzarix::hooks {

using LocationProviderSource = std::unique_ptr<device::LocationProvider> (*)();

// Installed once by the browser component at start.
void SetLocationProviderSource(LocationProviderSource source);

// Null when no source is installed or it has no model position to give.
std::unique_ptr<device::LocationProvider> ModelLocationProvider();

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_LOCATION_SOURCE_H_
