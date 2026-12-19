// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//
// Ported from Fury's PerturbLayoutEdge (core/patches/
// 0001-fp-config-plumbing.patch, commit 53f7807), Copyright 2026 The Fury
// Authors, BSD-3-Clause; see NOTICE. Fury moves layout units before the zoom
// adjustment; this takes the CSS value after it and the zoom, which is the
// same edge.

#include "luzarix/core/noise/client_rect_noise.h"

#include <cmath>

namespace luzarix::core {

namespace {

// Layout units per device pixel.
constexpr double kUnits = 64;

uint64_t Mix(uint64_t z) {
  z += 0x9e3779b97f4a7c15ULL;
  z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
  z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
  return z ^ (z >> 31);
}

bool Near(double value, double whole, double tolerance) {
  return std::fabs(value - whole) < tolerance;
}

}  // namespace

uint64_t ClientRectNoiseKey(const Seed& seed) {
  NoiseStream stream(seed, "client-rects", "edge");
  return stream.Next();
}

double ClientRectEdge(uint64_t key, double css, double zoom) {
  if (css == 0.0 || !(zoom > 0.0) || !std::isfinite(css)) {
    return css;
  }
  // Boxes on whole or quarter pixels stay exact: a 100px box measuring
  // 100.03 is no machine's.
  if (Near(css * 4, std::round(css * 4), 1e-4)) {
    return css;
  }
  // Only values layout produced (on its grid of 1/64 device pixel; floats of
  // the rect round a little); transformed boxes stay as they are.
  const double layout = css * zoom * kUnits;
  const double units = std::round(layout);
  if (!Near(layout, units, 0.01)) {
    return css;
  }
  const int64_t whole = static_cast<int64_t>(units);
  const int64_t phase = ((whole % 64) + 64) % 64;
  const uint64_t h = Mix(key ^ static_cast<uint64_t>(phase));
  // -2, -1, +1 or +2 units: never zero, so every moved edge carries the seed.
  const double steps = static_cast<double>((h & 1) + 1) * ((h & 2) ? 1 : -1);
  return (units + steps) / kUnits / zoom;
}

}  // namespace luzarix::core
