// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_GPU_DRIVER_FILTERING_H_
#define LUZARIX_CORE_GPU_DRIVER_FILTERING_H_

#include <cstdint>
#include <string_view>

namespace luzarix::core {

// The anisotropic filtering that the control panel of a graphics driver
// forces on every program (lbp/1 device.graphics_driver, ADR 0012). The driver
// changes the samplers a program creates; the program is not told, so
// getTexParameter() and the limits stay what they were.

// The host's level ("2", "4", "8", "16"), in the environment of its processes
// from the start (ADR 0008); absent: application-controlled.
inline constexpr char kAnisotropicFilteringVariable[] =
    "LUZARIX_ANISOTROPIC_FILTERING";

// The level |text| names; 0 (application-controlled) for anything else.
int AnisotropyLevel(std::string_view text);

// The filter of a sampler as Direct3D describes it (D3D11_FILTER and
// D3D12_FILTER number their values alike) and its MaxAnisotropy.
struct SamplerFilter {
  uint32_t filter = 0;
  uint32_t max_anisotropy = 0;

  bool operator==(const SamplerFilter&) const = default;
};

// What a driver forcing |level| makes of the sampler a program asks for: one
// that filters linearly in both directions, or anisotropically at any level,
// is anisotropic at |level|. Point, mixed, comparison and minimum / maximum
// samplers stay as asked, and so does every sampler at level 0.
SamplerFilter ForceAnisotropy(const SamplerFilter& asked, int level);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_GPU_DRIVER_FILTERING_H_
