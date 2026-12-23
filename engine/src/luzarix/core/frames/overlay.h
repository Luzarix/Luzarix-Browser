// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_FRAMES_OVERLAY_H_
#define LUZARIX_CORE_FRAMES_OVERLAY_H_

#include <cstdint>
#include <span>

#include "luzarix/core/frames/ring_writer.h"

namespace luzarix::core::frames {

// A picture lying over a page's: |height| rows of |stride| bytes, BGRA with
// alpha already multiplied in; its corner may lie outside the frame.
struct Overlay {
  std::span<const uint8_t> pixels;
  uint32_t stride = 0;
  uint32_t width = 0;
  uint32_t height = 0;
  int32_t x = 0;
  int32_t y = 0;

  // The part of a |frame_width| x |frame_height| frame it covers.
  FrameRect Covers(uint32_t frame_width, uint32_t frame_height) const;
};

// Draws |overlay| over |frame|, whose rows are |frame_width| pixels.
void DrawOver(std::span<uint8_t> frame,
              uint32_t frame_width,
              uint32_t frame_height,
              const Overlay& overlay);

}  // namespace luzarix::core::frames

#endif  // LUZARIX_CORE_FRAMES_OVERLAY_H_
