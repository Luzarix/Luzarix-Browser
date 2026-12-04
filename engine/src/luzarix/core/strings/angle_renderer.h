// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_STRINGS_ANGLE_RENDERER_H_
#define LUZARIX_CORE_STRINGS_ANGLE_RENDERER_H_

#include <cstdint>
#include <string>
#include <string_view>

namespace luzarix::core {

// WebGL UNMASKED_RENDERER_WEBGL on Windows (ANGLE on Direct3D 11):
// "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002504) Direct3D11 vs_5_0
// ps_5_0, D3D11)".
std::string AngleRendererD3D11(std::string_view vendor,
                               std::string_view device, uint16_t device_id);

// WebGL UNMASKED_RENDERER_WEBGL on a Mac (ANGLE on Metal):
// "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)".
std::string AngleRendererMetal(std::string_view chip);

// WebGL UNMASKED_VENDOR_WEBGL: "Google Inc. (NVIDIA)".
std::string AngleUnmaskedVendor(std::string_view vendor);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_STRINGS_ANGLE_RENDERER_H_
