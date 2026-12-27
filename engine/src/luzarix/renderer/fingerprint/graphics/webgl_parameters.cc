// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// The reading points follow Fury's WebGL parameters (core/patches/
// 0031-webgl-params.patch, commit 53f7807), BSD-3-Clause; see NOTICE.

#include "luzarix/renderer/fingerprint/graphics/webgl_parameters.h"

#include <algorithm>
#include <string>

#include "luzarix/core/gpu/webgl_parameters.h"
#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

namespace {

// GL_MAX_SAMPLES (GLES3/gl3.h).
constexpr uint32_t kMaxSamples = 0x8D57;

const core::WebGlView* View(bool webgl2) {
  const core::DeviceModel* model = ModelFor("webgl");
  if (!model) {
    return nullptr;
  }
  const std::optional<core::WebGlView>& view =
      webgl2 ? model->gpu.webgl2 : model->gpu.webgl;
  return view ? &*view : nullptr;
}

// The set's numbers of |pname| with how each grows; nullptr when the set
// does not name it.
const core::WebGlParameter* SetValue(bool webgl2,
                                     uint32_t pname,
                                     const core::WebGlParameterInfo** info) {
  const core::WebGlView* view = View(webgl2);
  *info = core::FindWebGlParameter(pname);
  if (!view || !*info) {
    return nullptr;
  }
  for (const core::WebGlParameter& parameter : view->parameters) {
    if (parameter.pname == pname &&
        parameter.values.size() == static_cast<size_t>((*info)->count)) {
      return &parameter;
    }
  }
  return nullptr;
}

double Claimed(bool webgl2, uint32_t pname, size_t index, double real) {
  const core::WebGlParameterInfo* info = nullptr;
  const core::WebGlParameter* value = SetValue(webgl2, pname, &info);
  if (!value || index >= value->values.size()) {
    return real;
  }
  return core::ClaimedLimit(index == 0 ? info->first : info->second,
                            value->values[index], real);
}

}  // namespace

int32_t WebGlIntLimit(bool webgl2, uint32_t pname, int32_t real) {
  return static_cast<int32_t>(Claimed(webgl2, pname, 0, real));
}

int64_t WebGlInt64Limit(bool webgl2, uint32_t pname, int64_t real) {
  return static_cast<int64_t>(
      Claimed(webgl2, pname, 0, static_cast<double>(real)));
}

float WebGlFloatLimit(bool webgl2, uint32_t pname, float real) {
  return static_cast<float>(Claimed(webgl2, pname, 0, real));
}

void WebGlIntLimits(bool webgl2, uint32_t pname, base::span<int32_t> real) {
  for (size_t i = 0; i < std::min<size_t>(real.size(), 2); ++i) {
    real[i] = static_cast<int32_t>(Claimed(webgl2, pname, i, real[i]));
  }
}

void WebGlFloatLimits(bool webgl2, uint32_t pname, base::span<float> real) {
  for (size_t i = 0; i < std::min<size_t>(real.size(), 2); ++i) {
    real[i] = static_cast<float>(Claimed(webgl2, pname, i, real[i]));
  }
}

bool WebGlWithinLimit(bool webgl2, uint32_t pname, int64_t value) {
  const double asked = static_cast<double>(value);
  return Claimed(webgl2, pname, 0, asked) == asked;
}

base::span<const int32_t> WebGlSampleCounts(base::span<const int32_t> real) {
  size_t above = 0;
  while (above < real.size() &&
         !WebGlWithinLimit(/*webgl2=*/true, kMaxSamples, real[above])) {
    ++above;
  }
  return real.subspan(above);
}

bool WebGlExtensionOn(bool webgl2, std::string_view name) {
  const core::WebGlView* view = View(webgl2);
  return !view || std::ranges::find(view->extensions, name) !=
                      view->extensions.end();
}

void WebGlShaderPrecision(bool webgl2,
                          uint32_t shader_type,
                          uint32_t precision_type,
                          int32_t& range_min,
                          int32_t& range_max,
                          int32_t& precision) {
  const core::WebGlView* view = View(webgl2);
  if (!view) {
    return;
  }
  for (const core::ShaderPrecision& set : view->shader_precisions) {
    if (set.shader_type == shader_type &&
        set.precision_type == precision_type) {
      const core::ShaderPrecision claimed = core::ClaimedPrecision(
          set, {shader_type, precision_type, range_min, range_max, precision});
      range_min = claimed.range_min;
      range_max = claimed.range_max;
      precision = claimed.precision;
      return;
    }
  }
}

}  // namespace luzarix::fingerprint
