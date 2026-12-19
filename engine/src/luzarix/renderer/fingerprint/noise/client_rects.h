// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_NOISE_CLIENT_RECTS_H_
#define LUZARIX_RENDERER_FINGERPRINT_NOISE_CLIENT_RECTS_H_

#include "base/containers/span.h"
#include "ui/gfx/geometry/quad_f.h"
#include "ui/gfx/geometry/rect_f.h"

// The profile's client-rect noise (row 13, core/noise/client_rect_noise.h)
// in the rectangles getClientRects() and getBoundingClientRect() of elements
// and ranges return, never in layout. Off unless the model's noise switches
// client_rects on; |zoom| is the frame's layout zoom (device scale factor
// and page zoom), so CSS pixels map back to layout units.
namespace luzarix::fingerprint {

gfx::RectF NoisedClientRect(float zoom, const gfx::RectF& rect);
void NoiseClientRects(float zoom, base::span<gfx::RectF> rects);

// Rectilinear quads become their noised rectangle; transformed ones stay.
void NoiseClientQuads(float zoom, base::span<gfx::QuadF> quads);

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_NOISE_CLIENT_RECTS_H_
