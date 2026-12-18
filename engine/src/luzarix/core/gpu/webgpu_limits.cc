// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/gpu/webgpu_limits.h"

#include <algorithm>

namespace luzarix::core {

namespace {

bool Undefined(uint64_t value) {
  return value == UINT32_MAX || value == UINT64_MAX;
}

}  // namespace

Better WebGpuLimitOrder(std::string_view name) {
  return name.starts_with("min") ? Better::kLower : Better::kHigher;
}

uint64_t ClaimedWebGpuLimit(std::string_view name,
                            uint64_t model,
                            uint64_t real) {
  if (Undefined(real)) {
    return real;
  }
  return WebGpuLimitOrder(name) == Better::kHigher ? std::min(model, real)
                                                   : std::max(model, real);
}

std::optional<std::string> WebGpuLimitRefusal(std::string_view name,
                                              uint64_t required,
                                              uint64_t supported) {
  const bool higher = WebGpuLimitOrder(name) == Better::kHigher;
  if (higher ? required <= supported : required >= supported) {
    return std::nullopt;
  }
  // As Dawn words it (dawn/native/Limits.cpp, ErrorData.cpp).
  return "Required limit (" + std::to_string(required) + ") is " +
         (higher ? "greater" : "lower") + " than the supported limit (" +
         std::to_string(supported) + ").\n - While validating " +
         std::string(name) + "\n - While validating required limits\n";
}

}  // namespace luzarix::core
