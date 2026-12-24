// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/capture/popup_capture.h"

#include <optional>
#include <utility>

#include "components/viz/common/surfaces/subtree_capture_id.h"
#include "components/viz/common/surfaces/video_capture_target.h"
#include "components/viz/host/host_frame_sink_manager.h"
#include "content/public/browser/render_widget_host_view.h"
#include "luzarix/browser/capture/frame_pixels.h"
#include "luzarix/browser/window/page_popups.h"
#include "media/capture/mojom/video_capture_buffer.mojom.h"
#include "media/capture/mojom/video_capture_types.mojom.h"
#include "mojo/public/cpp/bindings/remote.h"
#include "ui/aura/env.h"
#include "ui/aura/window.h"
#include "ui/compositor/compositor.h"

namespace luzarix::capture {

namespace {

// Of what the page draws into its own popup, or of all a window of the browser
// shows; of a panel what |panel| marks of that window.
std::unique_ptr<viz::ClientFrameSinkVideoCapturer> CapturerOf(
    const window::PagePopup& popup,
    viz::SubtreeCaptureId panel) {
  if (popup.view) {
    return popup.view->CreateVideoCapturer();
  }
  std::unique_ptr<viz::ClientFrameSinkVideoCapturer> capturer =
      aura::Env::GetInstance()
          ->context_factory()
          ->GetHostFrameSinkManager()
          ->CreateVideoCapturer();
  capturer->ChangeTarget(viz::VideoCaptureTarget(
      popup.root->GetRootWindow()->GetFrameSinkId(), panel));
  return capturer;
}

}  // namespace

PopupCapture::PopupCapture(const window::PagePopup& popup,
                           base::TimeDelta period,
                           Painted painted)
    : root_(popup.root),
      painted_(std::move(painted)),
      panel_(popup.root->IsRootWindow() ? aura::ScopedWindowCaptureRequest()
                                        : popup.root->MakeWindowCapturable()),
      capturer_(CapturerOf(popup, panel_.GetCaptureId())) {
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
  if (resized) {
    // As many pixels as the window has, or as fit its place in a frame that is
    // scaled down.
    capturer_->SetResolutionConstraints(gfx::Size(1, 1), place.size(),
                                        /*use_fixed_aspect_ratio=*/false);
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
