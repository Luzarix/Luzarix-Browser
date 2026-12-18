// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/capture/page_capture.h"

#include <algorithm>
#include <utility>
#include <vector>

#include "base/memory/read_only_shared_memory_region.h"
#include "base/time/time.h"
#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/capture/win/named_frame_ring.h"
#include "luzarix/browser/capture/win/shared_textures.h"
#include "luzarix/core/frames/ring_layout.h"
#include "luzarix/core/frames/ring_writer.h"
#include "media/base/video_frame.h"
#include "media/capture/mojom/video_capture_buffer.mojom.h"
#include "mojo/public/cpp/bindings/remote.h"
#include "ui/gfx/geometry/size_conversions.h"

namespace luzarix::capture {

namespace {

core::frames::FrameRect ToFrameRect(const gfx::Rect& rect) {
  return {static_cast<uint32_t>(rect.x()), static_cast<uint32_t>(rect.y()),
          static_cast<uint32_t>(rect.width()),
          static_cast<uint32_t>(rect.height())};
}

}  // namespace

PageCapture::PageCapture(content::RenderWidgetHostView* view,
                         std::wstring ring_name,
                         int max_fps,
                         bool textures,
                         gfx::Size max_size)
    : view_(view),
      ring_name_(std::move(ring_name)),
      textures_wanted_(textures),
      max_size_(max_size),
      capturer_(view->CreateVideoCapturer()) {
  capturer_->SetFormat(media::PIXEL_FORMAT_ARGB);
  capturer_->SetAutoThrottlingEnabled(false);
  capturer_->SetMinSizeChangePeriod(base::TimeDelta());
  capturer_->SetMinCapturePeriod(base::Seconds(1) / max_fps);
  MatchSize(TargetSize());
  capturer_->Start(this, viz::mojom::BufferFormatPreference::kDefault);
}

PageCapture::~PageCapture() {
  capturer_->StopAndResetConsumer();
}

gfx::Size PageCapture::TargetSize() const {
  // The ring holds device pixels of the view.
  gfx::Size size = gfx::ScaleToCeiledSize(view_->GetViewBounds().size(),
                                          view_->GetDeviceScaleFactor());
  if (!max_size_.IsEmpty() && !size.IsEmpty() &&
      (size.width() > max_size_.width() ||
       size.height() > max_size_.height())) {
    const float scale =
        std::min(static_cast<float>(max_size_.width()) / size.width(),
                 static_cast<float>(max_size_.height()) / size.height());
    size = gfx::ScaleToFlooredSize(size, scale);
    size.SetToMax(gfx::Size(1, 1));
  }
  return size;
}

bool PageCapture::MatchSize(const gfx::Size& size) {
  if (size.IsEmpty()) {
    return false;
  }
  if (size == size_ && ring_) {
    return true;
  }
  size_ = size;
  capturer_->SetResolutionConstraints(size, size, true);
  textures_.reset();
  ring_.reset();
  ring_ = NamedFrameRing::Create(ring_name_, size.width(), size.height());
  if (ring_ && textures_wanted_) {
    textures_ = SharedTextures::Create(ring_name_, size.width(), size.height(),
                                       core::frames::kWriterSlots);
    if (textures_) {
      ring_->EnableTextures(textures_->adapter_luid(),
                            SharedTextures::kDxgiFormat, textures_->count());
    }
  }
  return false;
}

void PageCapture::OnFrameCaptured(
    media::mojom::VideoBufferHandlePtr data,
    media::mojom::VideoFrameInfoPtr info,
    const gfx::Rect& content_rect,
    mojo::PendingRemote<viz::mojom::FrameSinkVideoConsumerFrameCallbacks>
        callbacks) {
  // Done() is sent when |done| goes out of scope.
  mojo::Remote<viz::mojom::FrameSinkVideoConsumerFrameCallbacks> done(
      std::move(callbacks));
  if (!MatchSize(TargetSize())) {
    capturer_->RequestRefreshFrame();
    return;
  }
  if (!ring_ || !data->is_read_only_shmem_region()) {
    return;
  }
  base::ReadOnlySharedMemoryMapping mapping =
      data->get_read_only_shmem_region().Map();
  if (!mapping.IsValid()) {
    return;
  }
  const size_t stride =
      media::VideoFrame::RowBytes(media::VideoFrame::Plane::kARGB,
                                  info->pixel_format, info->coded_size.width());
  const size_t first = content_rect.y() * stride + content_rect.x() * 4;
  const base::span<const uint8_t> pixels =
      base::span<const uint8_t>(mapping).subspan(first);

  std::vector<core::frames::FrameRect> damage;
  const std::optional<gfx::Rect>& update = info->metadata.capture.update_rect;
  if (update && !update->Contains(content_rect)) {
    gfx::Rect changed = *update;
    changed.Intersect(content_rect);
    changed.Offset(-content_rect.x(), -content_rect.y());
    damage.push_back(ToFrameRect(changed));
  }
  core::frames::FrameIn frame;
  frame.pixels = pixels;
  frame.stride = static_cast<uint32_t>(stride);
  frame.dpr_milli =
      static_cast<uint32_t>(view_->GetDeviceScaleFactor() * 1000 + 0.5f);
  frame.content = {0, 0, static_cast<uint32_t>(content_rect.width()),
                   static_cast<uint32_t>(content_rect.height())};
  frame.damage = damage;
  if (textures_) {
    const uint32_t texture = next_texture_++ % textures_->count();
    frame.fence_value = textures_->Upload(texture, pixels, frame.stride);
    frame.texture = texture;
    if (!ring_->HasPixelConsumer()) {
      frame.pixels = {};
    }
  }
  // The frame's time: when viz began capturing the composited picture.
  const base::TimeTicks captured =
      info->metadata.capture_begin_time.value_or(base::TimeTicks::Now());
  if (ring_->Publish(frame, NamedFrameRing::ToRingClock(captured))) {
    ++frames_;
    last_latency_ms_ = (base::TimeTicks::Now() - captured).InMillisecondsF();
  }
}

}  // namespace luzarix::capture
