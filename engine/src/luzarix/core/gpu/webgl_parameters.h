// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_GPU_WEBGL_PARAMETERS_H_
#define LUZARIX_CORE_GPU_WEBGL_PARAMETERS_H_

#include <cstdint>
#include <string_view>

#include "luzarix/core/gpu/gpu_set.h"

namespace luzarix::core {

// The WebGL limits a GPU set may claim (rows 8 and 34). A page reads them
// with getParameter() and meets them in validation, so each one is reported
// and enforced as the same number: the claimed one where it is no better
// than the real GPU's, the real one elsewhere. A set never makes a GPU look
// more capable than the one that renders.
//
// Parameters outside this table stay Chrome's own: the strings (VENDOR,
// VERSION, …) are the same on every GPU, the framebuffer's bits and samples
// follow the context attributes a page asks for, and
// MAX_CLIENT_WAIT_TIMEOUT_WEBGL is Blink's constant.

// Which way a limit grows on a more capable GPU.
enum class Better {
  // A maximum (MAX_TEXTURE_SIZE).
  kHigher,
  // A minimum or an alignment (MIN_PROGRAM_TEXEL_OFFSET,
  // UNIFORM_BUFFER_OFFSET_ALIGNMENT).
  kLower,
};

struct WebGlParameterInfo {
  // The WebGL name (MAX_TEXTURE_SIZE), as the catalogue keys it.
  std::string_view name;
  // The GL enum getParameter() takes.
  uint32_t pname = 0;
  // One number, or two (a range or a pair).
  int count = 1;
  Better first = Better::kHigher;
  // The second number of a range (ALIASED_POINT_SIZE_RANGE: the smallest
  // size is lower on a better GPU, the largest higher).
  Better second = Better::kHigher;
};

// The limit of |name| or of |pname|; nullptr when it is not a claimable limit.
const WebGlParameterInfo* FindWebGlParameter(std::string_view name);
const WebGlParameterInfo* FindWebGlParameter(uint32_t pname);

// The number a page sees of a limit: |model| where it is no better than
// |real|, else |real|.
double ClaimedLimit(Better better, double model, double real);

// The GL enums of a precision key of the catalogue ("VERTEX/HIGH_FLOAT");
// false when |key| is not one.
bool ShaderPrecisionKey(std::string_view key,
                        uint32_t& shader_type,
                        uint32_t& precision_type);

// getShaderPrecisionFormat(): every number of |model| where it is lower than
// |real|'s (a narrower range, fewer bits), else |real|'s.
ShaderPrecision ClaimedPrecision(const ShaderPrecision& model,
                                 const ShaderPrecision& real);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_GPU_WEBGL_PARAMETERS_H_
