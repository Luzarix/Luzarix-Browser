// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_GRAPHICS_WEBGL_STRINGS_H_
#define LUZARIX_RENDERER_FINGERPRINT_GRAPHICS_WEBGL_STRINGS_H_

#include <optional>
#include <string>

namespace luzarix::fingerprint {

// UNMASKED_VENDOR_WEBGL and UNMASKED_RENDERER_WEBGL of the model's GPU set
// (row 8); nullopt leaves Chrome's own (no model, WebGL left native, or a set
// without strings).
std::optional<std::string> WebGlUnmaskedVendor();
std::optional<std::string> WebGlUnmaskedRenderer();

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_GRAPHICS_WEBGL_STRINGS_H_
