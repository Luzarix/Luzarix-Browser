// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// The readback point follows Fury's WebGL parameters patch (core/patches/
// 0031-webgl-params.patch, ReadPixelsHelper, commit 53f7807), BSD-3-Clause;
// see NOTICE.

#include "luzarix/renderer/fingerprint/noise/webgl_readback.h"

#include <vector>

#include "base/compiler_specific.h"
#include "base/containers/span.h"
#include "luzarix/core/noise/canvas_edge_noise.h"
#include "luzarix/core/noise/seed.h"
#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

void NoiseWebGlPixels(int x,
                      int y,
                      int width,
                      int height,
                      int alignment,
                      uint8_t* data,
                      size_t size) {
  const core::DeviceModel* model = ModelFor("webgl");
  if (!model || !model->noise.webgl || !data || width <= 0 || height <= 0 ||
      alignment <= 0) {
    return;
  }
  const size_t pixel_bytes = static_cast<size_t>(width) * 4;
  const size_t step = static_cast<size_t>(alignment);
  const size_t row_bytes = (pixel_bytes + step - 1) / step * step;
  if (row_bytes * static_cast<size_t>(height - 1) + pixel_bytes > size) {
    return;
  }
  // SAFETY: readPixels() wrote |height| rows of |row_bytes| (the last one
  // possibly unpadded) into the |size| bytes at |data|, checked above.
  const base::span<uint8_t> pixels = UNSAFE_BUFFERS(base::span(data, size));
  const std::vector<uint8_t> original(pixels.begin(), pixels.end());
  core::EdgeNoiseLayout layout;
  layout.row_bytes = row_bytes;
  layout.covered = {x, y, width, height};
  layout.noised = layout.covered;
  // The region is its own world: neighbours outside it are not considered.
  layout.canvas_width = x + width;
  layout.canvas_height = y + height;
  layout.opaque_blends = false;
  core::ApplyEdgeNoise(core::WebGlNoiseKey(core::Seed(model->noise.seed)),
                       original, pixels, layout);
}

}  // namespace luzarix::fingerprint
