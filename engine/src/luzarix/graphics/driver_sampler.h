// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_GRAPHICS_DRIVER_SAMPLER_H_
#define LUZARIX_GRAPHICS_DRIVER_SAMPLER_H_

#include <cstdint>

#include "luzarix/core/gpu/driver_filtering.h"

namespace luzarix::graphics {

// The sampler this process creates when a program part (WebGL through ANGLE,
// canvas and WebGPU through Dawn) asks for one of |filter| (D3D11_FILTER,
// D3D12_FILTER) and |max_anisotropy|: the one the graphics driver of the
// host's profile makes of it (ADR 0012). The level is read once: a driver
// reads its settings when a program starts, too.
core::SamplerFilter DriverSampler(uint32_t filter, uint32_t max_anisotropy);

}  // namespace luzarix::graphics

#endif  // LUZARIX_GRAPHICS_DRIVER_SAMPLER_H_
