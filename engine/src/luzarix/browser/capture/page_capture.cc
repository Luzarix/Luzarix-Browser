// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/capture/page_capture.h"

#include <algorithm>
#include <utility>
#include <vector>

#include "base/functional/bind.h"
#include "base/time/time.h"
#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/capture/frame_pixels.h"
#include "luzarix/browser/capture/popup_capture.h"
#include "luzarix/browser/capture/win/named_frame_ring.h"
#include "luzarix/browser/capture/win/shared_textures.h"
#include "luzarix/core/frames/overlay.h"
#include "luzarix/core/frames/ring_layout.h"
#include "luzarix/core/frames/ring_writer.h"
#include "media/capture/mojom/video_capture_buffer.mojom.h"
#include "media/capture/mojom/video_capture_types.mojom.h"
#include "mojo/public/cpp/bindings/remote.h"
#include "ui/gfx/geometry/point_conversions.h"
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
      period_(base::Seconds(1) / max_fps),
      textures_wanted_(textures),
      max_size_(max_size),
      capturer_(view->CreateVideoCapturer()),
      popups_(view->GetNativeView(),
              base::BindRepeating(&PageCapture::OnPopupChanged,
                                  base::Unretained(this))) {
  capturer_->SetFormat(media::PIXEL_FORMAT_ARGB);
  capturer_->SetAutoThrottlingEnabled(false);
  capturer_->SetMinSizeChangePeriod(base::TimeDelta());
  capturer_->SetMinCapturePeriod(period_);
  MatchSize(TargetSize());
  capturer_->Start(this, viz::mojom::BufferFormatPreference::kDefault);
  OnPopupChanged();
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
  page_ = {};
  drawn_ = {};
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

gfx::Rect PageCapture::PopupPlace(content::RenderWidgetHostView& popup) const {
  const gfx::Rect page = view_->GetViewBounds();
  if (page.IsEmpty()) {
    return gfx::Rect();
  }
  const gfx::Rect bounds = popup.GetViewBounds();
  const float scale = static_cast<float>(size_.width()) / page.width();
  return gfx::Rect(
      gfx::ScaleToRoundedPoint(
          gfx::PointAtOffsetFromOrigin(bounds.origin() - page.origin()), scale),
      gfx::ScaleToCeiledSize(bounds.size(), scale));
}

void PageCapture::OnPopupChanged() {
  content::RenderWidgetHostView* popup = popups_.popup();
  if (!popup) {
    if (popup_) {
      popup_.reset();
      PublishWithPopup({}, base::TimeTicks::Now());
      page_ = {};
    }
    return;
  }
  if (!popup_ || popup_->popup() != popup) {
    popup_ = std::make_unique<PopupCapture>(
        popup, period_,
        base::BindRepeating(&PageCapture::OnPopupPainted,
                            base::Unretained(this)));
    // The page alone, to draw the popup over.
    capturer_->RequestRefreshFrame();
  }
  popup_->Place(PopupPlace(*popup));
}

void PageCapture::OnPopupPainted(base::TimeTicks captured) {
  PublishWithPopup({}, captured);
}

void PageCapture::PublishWithPopup(std::vector<core::frames::FrameRect> damage,
                                   base::TimeTicks captured) {
  if (!ring_ || page_.empty()) {
    return;
  }
  const uint32_t width = size_.width();
  const uint32_t height = size_.height();
  std::vector<uint8_t> picture = page_;
  const core::frames::FrameRect before = drawn_;
  drawn_ = {};
  if (popup_) {
    const core::frames::Overlay popup = popup_->picture();
    if (!popup.pixels.empty()) {
      core::frames::DrawOver(picture, width, height, popup);
      drawn_ = popup.Covers(width, height);
    }
  }
  for (const core::frames::FrameRect& part : {before, drawn_}) {
    if (part.width > 0) {
      damage.push_back(part);
    }
  }
  if (!damage.empty()) {
    Publish(picture, width * 4u, damage, captured);
  }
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
  const std::optional<FramePixels> frame =
      ReadFrame(*data, *info, content_rect);
  if (!ring_ || !frame) {
    return;
  }
  std::vector<core::frames::FrameRect> damage;
  if (popup_ && frame->size == size_) {
    CopyRows(*frame, page_);
    damage.push_back(ToFrameRect(frame->changed.value_or(gfx::Rect(size_))));
    PublishWithPopup(std::move(damage), frame->captured);
    return;
  }
  if (frame->changed) {
    damage.push_back(ToFrameRect(*frame->changed));
  }
  Publish(frame->pixels, frame->stride, damage, frame->captured);
}

void PageCapture::Publish(base::span<const uint8_t> pixels,
                          uint32_t stride,
                          base::span<const core::frames::FrameRect> damage,
                          base::TimeTicks captured) {
  core::frames::FrameIn frame;
  frame.pixels = pixels;
  frame.stride = stride;
  frame.dpr_milli =
      static_cast<uint32_t>(view_->GetDeviceScaleFactor() * 1000 + 0.5f);
  frame.content = {0, 0, static_cast<uint32_t>(size_.width()),
                   static_cast<uint32_t>(size_.height())};
  frame.damage = damage;
  if (textures_) {
    const uint32_t texture = next_texture_++ % textures_->count();
    frame.fence_value = textures_->Upload(texture, pixels, stride);
    frame.texture = texture;
    if (!ring_->HasPixelConsumer()) {
      frame.pixels = {};
    }
  }
  if (ring_->Publish(frame, NamedFrameRing::ToRingClock(captured))) {
    ++frames_;
    last_latency_ms_ = (base::TimeTicks::Now() - captured).InMillisecondsF();
  }
}

}  // namespace luzarix::capture
