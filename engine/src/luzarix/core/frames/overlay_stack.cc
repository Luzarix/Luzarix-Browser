// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/frames/overlay_stack.h"

#include <utility>

namespace luzarix::core::frames {

std::vector<FrameRect> OverlayStack::Draw(std::span<uint8_t> frame,
                                          uint32_t frame_width,
                                          uint32_t frame_height,
                                          std::span<const Overlay> overlays) {
  std::vector<FrameRect> changed = std::move(covered_);
  covered_.clear();
  for (const Overlay& overlay : overlays) {
    const FrameRect part = overlay.Covers(frame_width, frame_height);
    // One that has no picture yet covers nothing.
    if (overlay.pixels.empty() || part.width == 0) {
      continue;
    }
    DrawOver(frame, frame_width, frame_height, overlay);
    covered_.push_back(part);
  }
  changed.insert(changed.end(), covered_.begin(), covered_.end());
  return changed;
}

}  // namespace luzarix::core::frames
