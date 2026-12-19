// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0 AND BSD-3-Clause
//
// The edge noise is ported from Fury's client rects (core/patches/
// 0001-fp-config-plumbing.patch PerturbLayoutEdge, 0033-client-rects.patch,
// commit 53f7807), Copyright 2026 The Fury Authors, BSD-3-Clause; see NOTICE.

#ifndef LUZARIX_CORE_NOISE_CLIENT_RECT_NOISE_H_
#define LUZARIX_CORE_NOISE_CLIENT_RECT_NOISE_H_

#include <cstdint>

#include "luzarix/core/noise/seed.h"

namespace luzarix::core {

// Client-rect noise (row 13) that looks like another machine's text
// metrics: only edges that layout placed between pixels move (text, not
// boxes on whole or quarter pixels), by one or two layout units (1/64 of a
// device pixel), keyed on the edge's sub-pixel phase alone so a whole-pixel
// scroll keeps every width. The same edge always moves the same way, so an
// element and a Range over its text measure alike, and reads repeat.

// The key of a profile's client-rect noise: the same on every computer.
uint64_t ClientRectNoiseKey(const Seed& seed);

// One edge |css| (CSS pixels, as getBoundingClientRect() returns it) of a
// frame laid out at |zoom| device pixels per CSS pixel; |css| itself when it
// does not move.
double ClientRectEdge(uint64_t key, double css, double zoom);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_NOISE_CLIENT_RECT_NOISE_H_
