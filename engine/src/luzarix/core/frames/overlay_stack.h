// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_FRAMES_OVERLAY_STACK_H_
#define LUZARIX_CORE_FRAMES_OVERLAY_STACK_H_

#include <cstdint>
#include <span>
#include <vector>

#include "luzarix/core/frames/overlay.h"
#include "luzarix/core/frames/ring_writer.h"

namespace luzarix::core::frames {

// The pictures lying over a page's in frame after frame.
class OverlayStack {
 public:
  // Draws |overlays|, the lowest first, over the page's picture |frame|.
  // Returns the parts of the frame they may have changed since the last one:
  // what they covered there and what they cover here.
  std::vector<FrameRect> Draw(std::span<uint8_t> frame,
                              uint32_t frame_width,
                              uint32_t frame_height,
                              std::span<const Overlay> overlays);

  // The next frame has another size: all of it changed anyway.
  void Reset() { covered_.clear(); }

 private:
  // What they cover of the last frame.
  std::vector<FrameRect> covered_;
};

}  // namespace luzarix::core::frames

#endif  // LUZARIX_CORE_FRAMES_OVERLAY_STACK_H_
