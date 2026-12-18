// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/gpu/webgl_parameters.h"

#include <algorithm>
#include <array>

namespace luzarix::core {

namespace {

constexpr Better kHigher = Better::kHigher;
constexpr Better kLower = Better::kLower;

// GL enums from the Khronos headers (GLES2/gl2.h, gl2ext.h, GLES3/gl3.h).
constexpr auto kParameters = std::to_array<WebGlParameterInfo>({
    {"ALIASED_LINE_WIDTH_RANGE", 0x846E, 2, kLower, kHigher},
    {"ALIASED_POINT_SIZE_RANGE", 0x846D, 2, kLower, kHigher},
    {"MAX_3D_TEXTURE_SIZE", 0x8073, 1, kHigher, kHigher},
    {"MAX_ARRAY_TEXTURE_LAYERS", 0x88FF, 1, kHigher, kHigher},
    {"MAX_COLOR_ATTACHMENTS", 0x8CDF, 1, kHigher, kHigher},
    {"MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS", 0x8A33, 1, kHigher, kHigher},
    {"MAX_COMBINED_TEXTURE_IMAGE_UNITS", 0x8B4D, 1, kHigher, kHigher},
    {"MAX_COMBINED_UNIFORM_BLOCKS", 0x8A2E, 1, kHigher, kHigher},
    {"MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS", 0x8A31, 1, kHigher, kHigher},
    {"MAX_CUBE_MAP_TEXTURE_SIZE", 0x851C, 1, kHigher, kHigher},
    {"MAX_DRAW_BUFFERS", 0x8824, 1, kHigher, kHigher},
    {"MAX_ELEMENTS_INDICES", 0x80E9, 1, kHigher, kHigher},
    {"MAX_ELEMENTS_VERTICES", 0x80E8, 1, kHigher, kHigher},
    {"MAX_ELEMENT_INDEX", 0x8D6B, 1, kHigher, kHigher},
    {"MAX_FRAGMENT_INPUT_COMPONENTS", 0x9125, 1, kHigher, kHigher},
    {"MAX_FRAGMENT_UNIFORM_BLOCKS", 0x8A2D, 1, kHigher, kHigher},
    {"MAX_FRAGMENT_UNIFORM_COMPONENTS", 0x8B49, 1, kHigher, kHigher},
    {"MAX_FRAGMENT_UNIFORM_VECTORS", 0x8DFD, 1, kHigher, kHigher},
    {"MAX_PROGRAM_TEXEL_OFFSET", 0x8905, 1, kHigher, kHigher},
    {"MAX_RENDERBUFFER_SIZE", 0x84E8, 1, kHigher, kHigher},
    {"MAX_SAMPLES", 0x8D57, 1, kHigher, kHigher},
    {"MAX_SERVER_WAIT_TIMEOUT", 0x9111, 1, kHigher, kHigher},
    {"MAX_TEXTURE_IMAGE_UNITS", 0x8872, 1, kHigher, kHigher},
    {"MAX_TEXTURE_LOD_BIAS", 0x84FD, 1, kHigher, kHigher},
    {"MAX_TEXTURE_MAX_ANISOTROPY_EXT", 0x84FF, 1, kHigher, kHigher},
    {"MAX_TEXTURE_SIZE", 0x0D33, 1, kHigher, kHigher},
    {"MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS", 0x8C8A, 1, kHigher,
     kHigher},
    {"MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS", 0x8C8B, 1, kHigher, kHigher},
    {"MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS", 0x8C80, 1, kHigher, kHigher},
    {"MAX_UNIFORM_BLOCK_SIZE", 0x8A30, 1, kHigher, kHigher},
    {"MAX_UNIFORM_BUFFER_BINDINGS", 0x8A2F, 1, kHigher, kHigher},
    {"MAX_VARYING_COMPONENTS", 0x8B4B, 1, kHigher, kHigher},
    {"MAX_VARYING_VECTORS", 0x8DFC, 1, kHigher, kHigher},
    {"MAX_VERTEX_ATTRIBS", 0x8869, 1, kHigher, kHigher},
    {"MAX_VERTEX_OUTPUT_COMPONENTS", 0x9122, 1, kHigher, kHigher},
    {"MAX_VERTEX_TEXTURE_IMAGE_UNITS", 0x8B4C, 1, kHigher, kHigher},
    {"MAX_VERTEX_UNIFORM_BLOCKS", 0x8A2B, 1, kHigher, kHigher},
    {"MAX_VERTEX_UNIFORM_COMPONENTS", 0x8B4A, 1, kHigher, kHigher},
    {"MAX_VERTEX_UNIFORM_VECTORS", 0x8DFB, 1, kHigher, kHigher},
    {"MAX_VIEWPORT_DIMS", 0x0D3A, 2, kHigher, kHigher},
    {"MIN_PROGRAM_TEXEL_OFFSET", 0x8904, 1, kLower, kHigher},
    {"SUBPIXEL_BITS", 0x0D50, 1, kHigher, kHigher},
    {"UNIFORM_BUFFER_OFFSET_ALIGNMENT", 0x8A34, 1, kLower, kHigher},
});

struct NamedEnum {
  std::string_view name;
  uint32_t value;
};

constexpr auto kShaderTypes = std::to_array<NamedEnum>({
    {"VERTEX", 0x8B31},
    {"FRAGMENT", 0x8B30},
});

constexpr auto kPrecisionTypes = std::to_array<NamedEnum>({
    {"LOW_FLOAT", 0x8DF0},
    {"MEDIUM_FLOAT", 0x8DF1},
    {"HIGH_FLOAT", 0x8DF2},
    {"LOW_INT", 0x8DF3},
    {"MEDIUM_INT", 0x8DF4},
    {"HIGH_INT", 0x8DF5},
});

template <size_t N>
bool Lookup(const std::array<NamedEnum, N>& table,
            std::string_view name,
            uint32_t& value) {
  for (const NamedEnum& entry : table) {
    if (entry.name == name) {
      value = entry.value;
      return true;
    }
  }
  return false;
}

}  // namespace

const WebGlParameterInfo* FindWebGlParameter(std::string_view name) {
  for (const WebGlParameterInfo& info : kParameters) {
    if (info.name == name) {
      return &info;
    }
  }
  return nullptr;
}

const WebGlParameterInfo* FindWebGlParameter(uint32_t pname) {
  for (const WebGlParameterInfo& info : kParameters) {
    if (info.pname == pname) {
      return &info;
    }
  }
  return nullptr;
}

double ClaimedLimit(Better better, double model, double real) {
  return better == Better::kHigher ? std::min(model, real)
                                   : std::max(model, real);
}

bool ShaderPrecisionKey(std::string_view key,
                        uint32_t& shader_type,
                        uint32_t& precision_type) {
  const size_t slash = key.find('/');
  if (slash == std::string_view::npos) {
    return false;
  }
  return Lookup(kShaderTypes, key.substr(0, slash), shader_type) &&
         Lookup(kPrecisionTypes, key.substr(slash + 1), precision_type);
}

ShaderPrecision ClaimedPrecision(const ShaderPrecision& model,
                                 const ShaderPrecision& real) {
  ShaderPrecision result = real;
  result.range_min = std::min(model.range_min, real.range_min);
  result.range_max = std::min(model.range_max, real.range_max);
  result.precision = std::min(model.precision, real.precision);
  return result;
}

}  // namespace luzarix::core
