// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/frames/overlay.h"

#include <algorithm>
#include <cstddef>

namespace luzarix::core::frames {

namespace {

constexpr size_t kPixel = 4;
constexpr uint32_t kOpaque = 255;

// The span [start, start + length) cut to [0, limit): its start and length.
struct Cut {
  uint32_t start = 0;
  uint32_t length = 0;
};

Cut CutTo(int64_t start, uint32_t length, uint32_t limit) {
  const int64_t from = std::clamp<int64_t>(start, 0, limit);
  const int64_t to = std::clamp<int64_t>(start + length, from, limit);
  return {static_cast<uint32_t>(from), static_cast<uint32_t>(to - from)};
}

// One pixel over another, alpha multiplied in.
void Blend(std::span<uint8_t> under, std::span<const uint8_t> over) {
  const uint32_t rest = kOpaque - over[3];
  for (size_t channel = 0; channel < kPixel; ++channel) {
    const uint32_t kept = (under[channel] * rest + kOpaque / 2) / kOpaque;
    under[channel] =
        static_cast<uint8_t>(std::min(kOpaque, over[channel] + kept));
  }
}

}  // namespace

FrameRect Overlay::Covers(uint32_t frame_width, uint32_t frame_height) const {
  const Cut across = CutTo(x, width, frame_width);
  const Cut down = CutTo(y, height, frame_height);
  if (across.length == 0 || down.length == 0) {
    return {};
  }
  return {across.start, down.start, across.length, down.length};
}

void DrawOver(std::span<uint8_t> frame,
              uint32_t frame_width,
              uint32_t frame_height,
              const Overlay& overlay) {
  const FrameRect part = overlay.Covers(frame_width, frame_height);
  const size_t row_bytes = part.width * kPixel;
  for (uint32_t row = 0; row < part.height; ++row) {
    const size_t to = (size_t{part.y + row} * frame_width + part.x) * kPixel;
    const size_t from =
        static_cast<size_t>(int64_t{part.y} + row - overlay.y) *
            overlay.stride +
        static_cast<size_t>(int64_t{part.x} - overlay.x) * kPixel;
    const std::span<uint8_t> under = frame.subspan(to, row_bytes);
    const std::span<const uint8_t> over =
        overlay.pixels.subspan(from, row_bytes);
    for (size_t at = 0; at < row_bytes; at += kPixel) {
      Blend(under.subspan(at, kPixel), over.subspan(at, kPixel));
    }
  }
}

}  // namespace luzarix::core::frames
