// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CAPTURE_FRAME_PIXELS_H_
#define LUZARIX_BROWSER_CAPTURE_FRAME_PIXELS_H_

#include <cstdint>
#include <optional>
#include <vector>

#include "base/containers/span.h"
#include "base/memory/read_only_shared_memory_region.h"
#include "base/time/time.h"
#include "media/capture/mojom/video_capture_buffer.mojom-forward.h"
#include "media/capture/mojom/video_capture_types.mojom-forward.h"
#include "ui/gfx/geometry/rect.h"

namespace luzarix::capture {

// The picture inside a buffer of viz's capturer: BGRA, alpha multiplied in.
struct FramePixels {
  base::ReadOnlySharedMemoryMapping mapping;
  // From the first pixel of the picture; rows are |stride| bytes apart.
  base::span<const uint8_t> pixels;
  uint32_t stride = 0;
  gfx::Size size;
  // What changed since the frame before, inside the picture; none: all of it.
  std::optional<gfx::Rect> changed;
  // When viz began taking the composited picture.
  base::TimeTicks captured;
};

// Nullopt when the buffer is not in shared memory or cannot be mapped.
std::optional<FramePixels> ReadFrame(
    const media::mojom::VideoBufferHandle& buffer,
    const media::mojom::VideoFrameInfo& info,
    const gfx::Rect& content_rect);

// The picture into |out|, its rows without gaps.
void CopyRows(const FramePixels& frame, std::vector<uint8_t>& out);

}  // namespace luzarix::capture

#endif  // LUZARIX_BROWSER_CAPTURE_FRAME_PIXELS_H_
