// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/fingerprint/graphics/webgl_strings.h"

#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

namespace {

std::optional<std::string> NonEmpty(const std::string& value) {
  return value.empty() ? std::nullopt : std::optional<std::string>(value);
}

}  // namespace

std::optional<std::string> WebGlUnmaskedVendor() {
  const core::DeviceModel* model = ModelFor("webgl");
  return model ? NonEmpty(model->gpu.unmasked_vendor) : std::nullopt;
}

std::optional<std::string> WebGlUnmaskedRenderer() {
  const core::DeviceModel* model = ModelFor("webgl");
  return model ? NonEmpty(model->gpu.unmasked_renderer) : std::nullopt;
}

}  // namespace luzarix::fingerprint
