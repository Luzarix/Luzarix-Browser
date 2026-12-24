// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CAPTURE_POPUP_CAPTURE_H_
#define LUZARIX_BROWSER_CAPTURE_POPUP_CAPTURE_H_

#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "base/functional/callback.h"
#include "base/memory/raw_ptr.h"
#include "base/time/time.h"
#include "components/viz/host/client_frame_sink_video_capturer.h"
#include "luzarix/core/frames/overlay.h"
#include "services/viz/privileged/mojom/compositing/frame_sink_video_capture.mojom.h"
#include "ui/aura/scoped_window_capture_request.h"
#include "ui/gfx/geometry/rect.h"

namespace aura {
class Window;
}

namespace luzarix::window {
struct PagePopup;
}

namespace luzarix::capture {

// The pictures of a window open in front of a page, kept to be drawn over the
// page's.
class PopupCapture : public viz::mojom::FrameSinkVideoConsumer {
 public:
  using Painted = base::RepeatingCallback<void(base::TimeTicks captured)>;

  PopupCapture(const window::PagePopup& popup,
               base::TimeDelta period,
               Painted painted);
  PopupCapture(const PopupCapture&) = delete;
  PopupCapture& operator=(const PopupCapture&) = delete;
  ~PopupCapture() override;

  // Whose pictures these are: for comparison, the popup may have closed.
  const aura::Window* root() const { return root_; }

  // The popup covers |place| of the page's frame, not empty.
  void Place(const gfx::Rect& place);

  // The newest picture at its place; no pixels before the first.
  core::frames::Overlay picture() const;

 private:
  // viz::mojom::FrameSinkVideoConsumer:
  void OnFrameCaptured(
      media::mojom::VideoBufferHandlePtr data,
      media::mojom::VideoFrameInfoPtr info,
      const gfx::Rect& content_rect,
      mojo::PendingRemote<viz::mojom::FrameSinkVideoConsumerFrameCallbacks>
          callbacks) override;
  void OnNewCaptureVersion(
      const media::CaptureVersion& capture_version) override {}
  void OnFrameWithEmptyRegionCapture() override {}
  void OnStopped() override {}
  void OnLog(const std::string& message) override {}

  const raw_ptr<const aura::Window, DanglingUntriaged> root_;
  const Painted painted_;
  // Lets a part of a window be captured by itself; empty for a whole one.
  aura::ScopedWindowCaptureRequest panel_;
  std::unique_ptr<viz::ClientFrameSinkVideoCapturer> capturer_;
  bool started_ = false;
  gfx::Rect place_;
  // The newest picture, its rows without gaps.
  gfx::Size size_;
  std::vector<uint8_t> pixels_;
};

}  // namespace luzarix::capture

#endif  // LUZARIX_BROWSER_CAPTURE_POPUP_CAPTURE_H_
