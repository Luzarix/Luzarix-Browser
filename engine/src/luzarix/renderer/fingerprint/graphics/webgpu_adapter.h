// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_GRAPHICS_WEBGPU_ADAPTER_H_
#define LUZARIX_RENDERER_FINGERPRINT_GRAPHICS_WEBGPU_ADAPTER_H_

#include <cstdint>
#include <optional>
#include <string>
#include <string_view>

// The WebGPU adapter of the model's GPU set (rows 9 and 34): its info, the
// features it lists and its limits, never above the real adapter's. Without a
// model, or with WebGPU left native, every function leaves Chrome's own.
namespace luzarix::fingerprint {

struct WebGpuAdapterStrings {
  std::string vendor;
  std::string architecture;
  std::string device;
  std::string description;
};

// GPUAdapterInfo of the set; nullopt for a fallback (CPU) adapter, which
// keeps its own, and when the set has no adapter view.
std::optional<WebGpuAdapterStrings> WebGpuAdapterInfo(bool fallback_adapter);

// Whether the set's system has no WebGPU adapter: requestAdapter() resolves
// null.
bool WebGpuAdapterHidden();

// Whether a feature the real adapter offers is in the set; one the set
// leaves out is not listed and cannot be required.
bool WebGpuFeatureOn(std::string_view name);

// The limit |name| a page sees, from the real adapter's (or device's) |real|.
uint64_t WebGpuLimit(std::string_view name, uint64_t real);

// requestDevice() asking |required| of limit |name|: the message of the
// refusal when it is better than the set's limit, else nullopt.
std::optional<std::string> WebGpuLimitRefusal(std::string_view name,
                                              uint64_t required);

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_GRAPHICS_WEBGPU_ADAPTER_H_
