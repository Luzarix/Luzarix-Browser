// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_STRINGS_USER_AGENT_H_
#define LUZARIX_CORE_STRINGS_USER_AGENT_H_

#include <string>

#include "luzarix/core/device_model.h"

namespace luzarix::core {

// The reduced user agent string Chrome sends for |model|: a frozen platform
// part per OS and "Chrome/<major>.0.0.0".
std::string UserAgent(const DeviceModel& model);

// navigator.appVersion: the user agent without "Mozilla/".
std::string AppVersion(const DeviceModel& model);

// navigator.platform: "Win32" on Windows, "MacIntel" on every Mac (Apple
// Silicon included, as Chrome reports it).
std::string NavigatorPlatform(const DeviceModel& model);

// navigator.vendor.
std::string NavigatorVendor();

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_STRINGS_USER_AGENT_H_
