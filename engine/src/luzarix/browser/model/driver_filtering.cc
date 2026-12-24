// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/driver_filtering.h"

#include <memory>
#include <string>
#include <string_view>

#include "base/environment.h"
#include "base/strings/string_number_conversions.h"
#include "luzarix/core/gpu/driver_filtering.h"

namespace luzarix::model {

bool ReadGraphicsDriver(const base::DictValue& device, core::DeviceModel& out) {
  const base::DictValue* driver = device.FindDict("graphics_driver");
  const std::string* level =
      driver ? driver->FindString("anisotropic_filtering") : nullptr;
  if (!level) {
    return true;
  }
  // "x8", as the control panel shows it.
  std::string_view number = *level;
  if (!number.starts_with('x')) {
    return false;
  }
  number.remove_prefix(1);
  out.graphics_driver.anisotropic_filtering = core::AnisotropyLevel(number);
  return out.graphics_driver.anisotropic_filtering != 0;
}

bool HostFiltersLike(const core::DeviceModel& model) {
  const std::string level =
      base::Environment::Create()
          ->GetVar(core::kAnisotropicFilteringVariable)
          .value_or("");
  return core::AnisotropyLevel(level) == core::HostAnisotropy(model);
}

void SetHostFiltering(const core::DeviceModel& model) {
  const std::unique_ptr<base::Environment> environment =
      base::Environment::Create();
  if (const int level = core::HostAnisotropy(model)) {
    environment->SetVar(core::kAnisotropicFilteringVariable,
                        base::NumberToString(level));
  } else {
    environment->UnSetVar(core::kAnisotropicFilteringVariable);
  }
}

}  // namespace luzarix::model
