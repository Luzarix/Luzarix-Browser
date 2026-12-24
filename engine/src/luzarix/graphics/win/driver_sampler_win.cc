// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/graphics/driver_sampler.h"

#include <windows.h>

#include <string>

namespace luzarix::graphics {

namespace {

int HostLevel() {
  std::string value(8, '\0');
  const DWORD length = ::GetEnvironmentVariableA(
      core::kAnisotropicFilteringVariable, value.data(),
      static_cast<DWORD>(value.size()));
  // 0: absent; at least the buffer's size: too long to be a level.
  if (length == 0 || length >= value.size()) {
    return 0;
  }
  value.resize(length);
  return core::AnisotropyLevel(value);
}

}  // namespace

core::SamplerFilter DriverSampler(uint32_t filter, uint32_t max_anisotropy) {
  static const int level = HostLevel();
  return core::ForceAnisotropy({filter, max_anisotropy}, level);
}

}  // namespace luzarix::graphics
