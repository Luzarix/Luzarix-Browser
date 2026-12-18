// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// The reading points follow Fury's WebGPU adapter (core/patches/
// 0032-webgpu-adapter.patch, commit 53f7807), BSD-3-Clause; see NOTICE.

#include "luzarix/renderer/fingerprint/graphics/webgpu_adapter.h"

#include <algorithm>

#include "luzarix/core/gpu/webgpu_limits.h"
#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

namespace {

const core::WebGpuView* View() {
  const core::DeviceModel* model = ModelFor("webgpu");
  return model && model->gpu.webgpu ? &*model->gpu.webgpu : nullptr;
}

const core::WebGpuLimit* SetLimit(std::string_view name) {
  const core::WebGpuView* view = View();
  if (!view) {
    return nullptr;
  }
  for (const core::WebGpuLimit& limit : view->limits) {
    if (limit.name == name) {
      return &limit;
    }
  }
  return nullptr;
}

}  // namespace

std::optional<WebGpuAdapterStrings> WebGpuAdapterInfo(bool fallback_adapter) {
  const core::WebGpuView* view = View();
  if (!view || fallback_adapter) {
    return std::nullopt;
  }
  return WebGpuAdapterStrings{view->vendor, view->architecture, view->device,
                              view->description};
}

bool WebGpuAdapterHidden() {
  const core::DeviceModel* model = ModelFor("webgpu");
  return model && model->gpu.no_webgpu_adapter;
}

bool WebGpuFeatureOn(std::string_view name) {
  const core::WebGpuView* view = View();
  return !view ||
         std::ranges::find(view->features, name) != view->features.end();
}

uint64_t WebGpuLimit(std::string_view name, uint64_t real) {
  const core::WebGpuLimit* limit = SetLimit(name);
  return limit ? core::ClaimedWebGpuLimit(name, limit->value, real) : real;
}

std::optional<std::string> WebGpuLimitRefusal(std::string_view name,
                                              uint64_t required) {
  const core::WebGpuLimit* limit = SetLimit(name);
  return limit ? core::WebGpuLimitRefusal(name, required, limit->value)
               : std::nullopt;
}

}  // namespace luzarix::fingerprint
