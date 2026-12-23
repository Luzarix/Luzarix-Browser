// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/capture/frame_pixels.h"

#include <utility>

#include "media/base/video_frame.h"
#include "media/capture/mojom/video_capture_buffer.mojom.h"
#include "media/capture/mojom/video_capture_types.mojom.h"

namespace luzarix::capture {

std::optional<FramePixels> ReadFrame(
    const media::mojom::VideoBufferHandle& buffer,
    const media::mojom::VideoFrameInfo& info,
    const gfx::Rect& content_rect) {
  if (!buffer.is_read_only_shmem_region()) {
    return std::nullopt;
  }
  FramePixels frame;
  frame.mapping = buffer.get_read_only_shmem_region().Map();
  if (!frame.mapping.IsValid()) {
    return std::nullopt;
  }
  frame.stride = static_cast<uint32_t>(
      media::VideoFrame::RowBytes(media::VideoFrame::Plane::kARGB,
                                  info.pixel_format, info.coded_size.width()));
  const size_t first =
      size_t{frame.stride} * content_rect.y() + content_rect.x() * 4u;
  frame.pixels = base::span<const uint8_t>(frame.mapping).subspan(first);
  frame.size = content_rect.size();
  const std::optional<gfx::Rect>& update = info.metadata.capture.update_rect;
  if (update && !update->Contains(content_rect)) {
    gfx::Rect changed = *update;
    changed.Intersect(content_rect);
    changed.Offset(-content_rect.x(), -content_rect.y());
    frame.changed = changed;
  }
  frame.captured =
      info.metadata.capture_begin_time.value_or(base::TimeTicks::Now());
  return frame;
}

void CopyRows(const FramePixels& frame, std::vector<uint8_t>& out) {
  const size_t row = frame.size.width() * 4u;
  out.resize(row * frame.size.height());
  for (int at = 0; at < frame.size.height(); ++at) {
    base::span(out)
        .subspan(at * row, row)
        .copy_from(frame.pixels.subspan(size_t{frame.stride} * at, row));
  }
}

}  // namespace luzarix::capture
