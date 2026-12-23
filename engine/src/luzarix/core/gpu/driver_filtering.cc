// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/gpu/driver_filtering.h"

namespace luzarix::core {

namespace {

// D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT, D3D11_FILTER_MIN_MAG_MIP_LINEAR and
// D3D11_FILTER_ANISOTROPIC. The comparison, minimum and maximum variants add
// bits above these.
constexpr uint32_t kLinearMipPoint = 0x14;
constexpr uint32_t kLinearMipLinear = 0x15;
constexpr uint32_t kAnisotropic = 0x55;

}  // namespace

int AnisotropyLevel(std::string_view text) {
  if (text == "2") {
    return 2;
  }
  if (text == "4") {
    return 4;
  }
  if (text == "8") {
    return 8;
  }
  return text == "16" ? 16 : 0;
}

SamplerFilter ForceAnisotropy(const SamplerFilter& asked, int level) {
  const bool filtered = asked.filter == kLinearMipPoint ||
                        asked.filter == kLinearMipLinear ||
                        asked.filter == kAnisotropic;
  if (level < 2 || !filtered) {
    return asked;
  }
  return {kAnisotropic, static_cast<uint32_t>(level)};
}

}  // namespace luzarix::core
