// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_STRINGS_CLIENT_HINTS_H_
#define LUZARIX_CORE_STRINGS_CLIENT_HINTS_H_

#include <string>
#include <vector>

#include "luzarix/core/device_model.h"

namespace luzarix::core {

struct BrandVersion {
  std::string brand;
  std::string version;
};

// The brand list of Sec-CH-UA / userAgentData.brands: "Google Chrome",
// "Chromium" and a GREASE brand, ordered and greased by the major version as
// Chrome does. With |full_versions|, the full version list.
std::vector<BrandVersion> BrandList(const DeviceModel& model,
                                    bool full_versions);

// The Sec-CH-UA header value: "Brand";v="158", ...
std::string SecChUa(const std::vector<BrandVersion>& brands);

// Sec-CH-UA-Platform: "Windows" or "macOS".
std::string ChPlatform(const DeviceModel& model);

// Sec-CH-UA-Platform-Version: the Windows API contract version for the build
// ("19.0.0" for Windows 11 24H2) or the macOS version ("15.5.0").
std::string ChPlatformVersion(const DeviceModel& model);

// Sec-CH-UA-Arch: "x86" or "arm".
std::string ChArch(const DeviceModel& model);

// Sec-CH-UA-Bitness: "64" or "32".
std::string ChBitness(const DeviceModel& model);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_STRINGS_CLIENT_HINTS_H_
