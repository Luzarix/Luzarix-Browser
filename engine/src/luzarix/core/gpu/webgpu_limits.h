// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_GPU_WEBGPU_LIMITS_H_
#define LUZARIX_CORE_GPU_WEBGPU_LIMITS_H_

#include <cstdint>
#include <optional>
#include <string>
#include <string_view>

#include "luzarix/core/gpu/gpu_set.h"

namespace luzarix::core {

// The WebGPU adapter limits a GPU set claims (rows 9 and 34). As with WebGL,
// a limit is the set's where it is no better than the real adapter's and the
// real one elsewhere, and a device asked for more than the reported limit is
// refused as Dawn refuses one above a real adapter's.

// "min…" limits are alignments (lower is better), the rest maxima.
Better WebGpuLimitOrder(std::string_view name);

// The limit a page sees. An undefined |real| (all bits set) stays as it is.
uint64_t ClaimedWebGpuLimit(std::string_view name,
                            uint64_t model,
                            uint64_t real);

// requestDevice() asking |required| of limit |name| when the adapter reports
// |supported|: Dawn's message of the refusal (OperationError), or nullopt
// when |required| is no better than |supported|.
std::optional<std::string> WebGpuLimitRefusal(std::string_view name,
                                              uint64_t required,
                                              uint64_t supported);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_GPU_WEBGPU_LIMITS_H_
