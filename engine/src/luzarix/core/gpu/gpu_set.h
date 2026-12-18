// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_GPU_GPU_SET_H_
#define LUZARIX_CORE_GPU_GPU_SET_H_

#include <cstdint>
#include <string>
#include <vector>

namespace luzarix::core {

// What a page reads of the GPU through WebGL and WebGPU: the views of the
// catalogue GPU set (lb-catalog gpu_sets) the model names. Every number is
// the claimed GPU's; the engine reports and enforces it only up to the real
// GPU's (core/gpu/webgl_parameters.h, core/gpu/webgpu_limits.h).

// Which way a limit grows on a more capable GPU.
enum class Better {
  // A maximum (MAX_TEXTURE_SIZE, maxBufferSize).
  kHigher,
  // A minimum or an alignment (MIN_PROGRAM_TEXEL_OFFSET,
  // minUniformBufferOffsetAlignment).
  kLower,
};

// One getParameter() limit of the set: its GL enum and one number, or two
// for a range (ALIASED_POINT_SIZE_RANGE) or a pair (MAX_VIEWPORT_DIMS).
struct WebGlParameter {
  uint32_t pname = 0;
  std::vector<double> values;
};

// getShaderPrecisionFormat(shader_type, precision_type) of the set.
struct ShaderPrecision {
  uint32_t shader_type = 0;
  uint32_t precision_type = 0;
  int range_min = 0;
  int range_max = 0;
  int precision = 0;
};

// One WebGL context version (WebGL 1 or WebGL 2) of the set.
struct WebGlView {
  // The limits the set names; parameters it leaves out stay Chrome's.
  std::vector<WebGlParameter> parameters;
  // getSupportedExtensions(): an extension left out is unavailable.
  std::vector<std::string> extensions;
  std::vector<ShaderPrecision> shader_precisions;
};

// One adapter limit of the set (GPUSupportedLimits, by its IDL name).
struct WebGpuLimit {
  std::string name;
  uint64_t value = 0;
};

// The WebGPU adapter of the set.
struct WebGpuView {
  // GPUAdapterInfo.
  std::string vendor;
  std::string architecture;
  std::string device;
  std::string description;
  // GPUSupportedFeatures: a feature left out is unavailable.
  std::vector<std::string> features;
  std::vector<WebGpuLimit> limits;
};

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_GPU_GPU_SET_H_
