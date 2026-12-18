// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/common/gpu_set_mojom.h"

namespace luzarix {

namespace {

mojom::WebGlViewPtr WebGlToMojom(const core::WebGlView& view) {
  auto result = mojom::WebGlView::New();
  for (const core::WebGlParameter& parameter : view.parameters) {
    result->parameters.push_back(
        mojom::WebGlParameter::New(parameter.pname, parameter.values));
  }
  result->extensions = view.extensions;
  for (const core::ShaderPrecision& precision : view.shader_precisions) {
    result->shader_precisions.push_back(mojom::ShaderPrecision::New(
        precision.shader_type, precision.precision_type, precision.range_min,
        precision.range_max, precision.precision));
  }
  return result;
}

core::WebGlView WebGlFromMojom(const mojom::WebGlView& view) {
  core::WebGlView result;
  for (const mojom::WebGlParameterPtr& parameter : view.parameters) {
    if (parameter) {
      result.parameters.push_back({parameter->pname, parameter->values});
    }
  }
  result.extensions = view.extensions;
  for (const mojom::ShaderPrecisionPtr& precision : view.shader_precisions) {
    if (precision) {
      result.shader_precisions.push_back(
          {precision->shader_type, precision->precision_type,
           precision->range_min, precision->range_max, precision->precision});
    }
  }
  return result;
}

mojom::WebGpuViewPtr WebGpuToMojom(const core::WebGpuView& view) {
  auto result = mojom::WebGpuView::New();
  result->vendor = view.vendor;
  result->architecture = view.architecture;
  result->device = view.device;
  result->description = view.description;
  result->features = view.features;
  for (const core::WebGpuLimit& limit : view.limits) {
    result->limits.push_back(mojom::WebGpuLimit::New(limit.name, limit.value));
  }
  return result;
}

core::WebGpuView WebGpuFromMojom(const mojom::WebGpuView& view) {
  core::WebGpuView result;
  result.vendor = view.vendor;
  result.architecture = view.architecture;
  result.device = view.device;
  result.description = view.description;
  result.features = view.features;
  for (const mojom::WebGpuLimitPtr& limit : view.limits) {
    if (limit) {
      result.limits.push_back({limit->name, limit->value});
    }
  }
  return result;
}

}  // namespace

mojom::GpuModelPtr GpuToMojom(const core::GpuModel& gpu) {
  auto result = mojom::GpuModel::New();
  result->unmasked_vendor = gpu.unmasked_vendor;
  result->unmasked_renderer = gpu.unmasked_renderer;
  if (gpu.webgl) {
    result->webgl = WebGlToMojom(*gpu.webgl);
  }
  if (gpu.webgl2) {
    result->webgl2 = WebGlToMojom(*gpu.webgl2);
  }
  if (gpu.webgpu) {
    result->webgpu = WebGpuToMojom(*gpu.webgpu);
  }
  result->no_webgpu_adapter = gpu.no_webgpu_adapter;
  return result;
}

core::GpuModel GpuFromMojom(const mojom::GpuModel& gpu) {
  core::GpuModel result;
  result.unmasked_vendor = gpu.unmasked_vendor;
  result.unmasked_renderer = gpu.unmasked_renderer;
  if (gpu.webgl) {
    result.webgl = WebGlFromMojom(*gpu.webgl);
  }
  if (gpu.webgl2) {
    result.webgl2 = WebGlFromMojom(*gpu.webgl2);
  }
  if (gpu.webgpu) {
    result.webgpu = WebGpuFromMojom(*gpu.webgpu);
  }
  result.no_webgpu_adapter = gpu.no_webgpu_adapter;
  return result;
}

}  // namespace luzarix
