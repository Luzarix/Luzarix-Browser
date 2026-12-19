// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// The reading points are those of fingerprint-chromium's client rects
// (patches/extra/fingerprint/014-client-rects.patch, commit 13b89ea),
// BSD-3-Clause; see NOTICE.

#include "luzarix/renderer/fingerprint/noise/client_rects.h"

#include <optional>

#include "luzarix/core/noise/client_rect_noise.h"
#include "luzarix/core/noise/seed.h"
#include "luzarix/renderer/fingerprint/process_model.h"

namespace luzarix::fingerprint {

namespace {

std::optional<uint64_t> RectKey() {
  const core::DeviceModel* model = ModelFor("client_rects");
  if (!model || !model->noise.client_rects) {
    return std::nullopt;
  }
  return core::ClientRectNoiseKey(core::Seed(model->noise.seed));
}

gfx::RectF Noised(uint64_t key, float zoom, const gfx::RectF& rect) {
  const double left = core::ClientRectEdge(key, rect.x(), zoom);
  const double top = core::ClientRectEdge(key, rect.y(), zoom);
  const double right = core::ClientRectEdge(key, rect.right(), zoom);
  const double bottom = core::ClientRectEdge(key, rect.bottom(), zoom);
  if (right < left || bottom < top) {
    return rect;
  }
  return gfx::RectF(static_cast<float>(left), static_cast<float>(top),
                    static_cast<float>(right - left),
                    static_cast<float>(bottom - top));
}

}  // namespace

gfx::RectF NoisedClientRect(float zoom, const gfx::RectF& rect) {
  const std::optional<uint64_t> key = RectKey();
  return key ? Noised(*key, zoom, rect) : rect;
}

void NoiseClientRects(float zoom, base::span<gfx::RectF> rects) {
  if (const std::optional<uint64_t> key = RectKey()) {
    for (gfx::RectF& rect : rects) {
      rect = Noised(*key, zoom, rect);
    }
  }
}

void NoiseClientQuads(float zoom, base::span<gfx::QuadF> quads) {
  if (const std::optional<uint64_t> key = RectKey()) {
    for (gfx::QuadF& quad : quads) {
      if (quad.IsRectilinear()) {
        quad = gfx::QuadF(Noised(*key, zoom, quad.BoundingBox()));
      }
    }
  }
}

}  // namespace luzarix::fingerprint
