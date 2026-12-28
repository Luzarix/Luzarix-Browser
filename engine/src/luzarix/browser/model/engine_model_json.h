// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_ENGINE_MODEL_JSON_H_
#define LUZARIX_BROWSER_MODEL_ENGINE_MODEL_JSON_H_

#include <optional>
#include <string>
#include <string_view>

#include "base/values.h"
#include "luzarix/core/device_model.h"

namespace luzarix::model {

// Reads the resolved device model of a context: the "model" object of lbc/1
// contexts.open (docs/reference/control.md), the parts the engine computes surfaces
// from. The claimed browser version is always |engine_version|. On a
// malformed model returns nullopt and names the first bad member in |error|.
std::optional<core::DeviceModel> ParseEngineModel(
    const base::DictValue& model,
    std::string_view engine_version,
    std::string& error);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_ENGINE_MODEL_JSON_H_
