// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_GRAPHICS_WEBGL_PARAMETERS_H_
#define LUZARIX_RENDERER_FINGERPRINT_GRAPHICS_WEBGL_PARAMETERS_H_

#include <cstdint>
#include <string_view>

#include "base/containers/span.h"

// WebGL limits, extensions and shader precisions of the model's GPU set
// (rows 8 and 34). Each limit function takes the real GPU's value as Chrome
// read it and returns what a page reads and what validation enforces: the
// set's value where it is lower than the real one (core/gpu/
// webgl_parameters.h), the real one elsewhere. Without a model, with WebGL
// left native, or for a parameter the set does not name, the real value.
namespace luzarix::fingerprint {

int32_t WebGlIntLimit(bool webgl2, uint32_t pname, int32_t real);
int64_t WebGlInt64Limit(bool webgl2, uint32_t pname, int64_t real);
float WebGlFloatLimit(bool webgl2, uint32_t pname, float real);

// Two-number limits (ALIASED_*_RANGE, MAX_VIEWPORT_DIMS): the first two
// numbers of |real| are lowered in place.
void WebGlIntLimits(bool webgl2, uint32_t pname, base::span<int32_t> real);
void WebGlFloatLimits(bool webgl2, uint32_t pname, base::span<float> real);

// Whether |value| (a size or count a page asks for) is within the set's limit
// |pname|; the real GPU's own limit is checked by Chrome.
bool WebGlWithinLimit(bool webgl2, uint32_t pname, int64_t value);

// getInternalformatParameter(): the sample counts the real GPU has for a
// format, highest first, without those above the set's MAX_SAMPLES.
base::span<const int32_t> WebGlSampleCounts(base::span<const int32_t> real);

// Whether an extension the real GPU offers is in the set: one the set leaves
// out is unavailable (not listed, getExtension() null, its enums invalid).
bool WebGlExtensionOn(bool webgl2, std::string_view name);

// getShaderPrecisionFormat(): the real GPU's range and precision, lowered to
// the set's.
void WebGlShaderPrecision(bool webgl2,
                          uint32_t shader_type,
                          uint32_t precision_type,
                          int32_t& range_min,
                          int32_t& range_max,
                          int32_t& precision);

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_GRAPHICS_WEBGL_PARAMETERS_H_
