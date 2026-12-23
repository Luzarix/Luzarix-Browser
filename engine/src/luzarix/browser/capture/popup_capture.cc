// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/capture/popup_capture.h"

#include <optional>
#include <utility>

#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/capture/frame_pixels.h"
#include "media/capture/mojom/video_capture_buffer.mojom.h"
#include "media/capture/mojom/video_capture_types.mojom.h"
#include "mojo/public/cpp/bindings/remote.h"

namespace luzarix::capture {

PopupCapture::PopupCapture(content::RenderWidgetHostView* popup,
                           base::TimeDelta period,
                           Painted painted)
    : popup_(popup),
      painted_(std::move(painted)),
      capturer_(popup->CreateVideoCapturer()) {
  capturer_->SetFormat(media::PIXEL_FORMAT_ARGB);
  capturer_->SetAutoThrottlingEnabled(false);
  capturer_->SetMinSizeChangePeriod(base::TimeDelta());
  capturer_->SetMinCapturePeriod(period);
}

PopupCapture::~PopupCapture() {
  if (started_) {
    capturer_->StopAndResetConsumer();
  }
}

void PopupCapture::Place(const gfx::Rect& place) {
  const bool resized = place.size() != place_.size();
  place_ = place;
  if (resized && !place.IsEmpty()) {
    capturer_->SetResolutionConstraints(place.size(), place.size(), true);
    if (!started_) {
      started_ = true;
      capturer_->Start(this, viz::mojom::BufferFormatPreference::kDefault);
    }
  }
}

core::frames::Overlay PopupCapture::picture() const {
  return {pixels_,
          static_cast<uint32_t>(size_.width()) * 4u,
          static_cast<uint32_t>(size_.width()),
          static_cast<uint32_t>(size_.height()),
          place_.x(),
          place_.y()};
}

void PopupCapture::OnFrameCaptured(
    media::mojom::VideoBufferHandlePtr data,
    media::mojom::VideoFrameInfoPtr info,
    const gfx::Rect& content_rect,
    mojo::PendingRemote<viz::mojom::FrameSinkVideoConsumerFrameCallbacks>
        callbacks) {
  // Done() is sent when |done| goes out of scope.
  mojo::Remote<viz::mojom::FrameSinkVideoConsumerFrameCallbacks> done(
      std::move(callbacks));
  const std::optional<FramePixels> frame =
      ReadFrame(*data, *info, content_rect);
  if (!frame) {
    return;
  }
  size_ = frame->size;
  CopyRows(*frame, pixels_);
  painted_.Run(frame->captured);
}

}  // namespace luzarix::capture
