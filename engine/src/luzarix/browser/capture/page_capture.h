// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CAPTURE_PAGE_CAPTURE_H_
#define LUZARIX_BROWSER_CAPTURE_PAGE_CAPTURE_H_

#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "base/containers/span.h"
#include "base/memory/raw_ptr.h"
#include "base/time/time.h"
#include "components/viz/host/client_frame_sink_video_capturer.h"
#include "luzarix/browser/window/page_popups.h"
#include "luzarix/core/frames/ring_writer.h"
#include "services/viz/privileged/mojom/compositing/frame_sink_video_capture.mojom.h"
#include "ui/gfx/geometry/rect.h"
#include "ui/gfx/geometry/size.h"

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::capture {

class NamedFrameRing;
class PopupCapture;
class SharedTextures;

// Pictures of one page into a frame ring (docs/frames.md): viz's
// FrameSinkVideoCapturer on the page's view, BGRA in shared memory, each frame
// copied into the ring with its damage. The capturer delivers a frame only
// when the picture changes, so an idle page costs nothing. The popup the page
// has open (the list of a <select>, a picker) is a window of its own: it is
// captured beside the page and drawn over it.
class PageCapture : public viz::mojom::FrameSinkVideoConsumer {
 public:
  // Starts capturing |view| into the ring |ring_name| at most |max_fps|; with
  // |textures|, frames also go into the ring's shared GPU textures (lfr 1.1)
  // and carry pixels only while a pixel consumer is registered. A non-empty
  // |max_size| scales the frames down to fit it (device pixels).
  PageCapture(content::RenderWidgetHostView* view,
              std::wstring ring_name,
              int max_fps,
              bool textures,
              gfx::Size max_size = gfx::Size());
  PageCapture(const PageCapture&) = delete;
  PageCapture& operator=(const PageCapture&) = delete;
  ~PageCapture() override;

  uint64_t frames() const { return frames_; }
  // Capture-to-delivery time of the newest frame, in milliseconds.
  double last_latency_ms() const { return last_latency_ms_; }
  // The frame size in pixels; empty until the view has a size.
  const gfx::Size& size() const { return size_; }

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

  // The frame size for the view's current size: its device pixels, scaled
  // down to fit |max_size_|.
  gfx::Size TargetSize() const;
  // What the page's popup covers of the frame.
  gfx::Rect PopupPlace(content::RenderWidgetHostView& popup) const;
  // The page's popup opened, moved, changed its size or closed.
  void OnPopupChanged();
  void OnPopupPainted(base::TimeTicks captured);
  // Publishes the page's last picture with the popup over it. |damage|: what
  // changed of the page; the place of the popup is added.
  void PublishWithPopup(std::vector<core::frames::FrameRect> damage,
                        base::TimeTicks captured);
  // Publishes rows of |stride| bytes; no |damage| means all of them.
  void Publish(base::span<const uint8_t> pixels,
               uint32_t stride,
               base::span<const core::frames::FrameRect> damage,
               base::TimeTicks captured);
  // Follows the frame size: new constraints and, for a new size, a new ring;
  // false when the size changed (or is empty).
  bool MatchSize(const gfx::Size& size);

  const raw_ptr<content::RenderWidgetHostView> view_;
  const std::wstring ring_name_;
  const base::TimeDelta period_;
  const bool textures_wanted_;
  const gfx::Size max_size_;
  std::unique_ptr<viz::ClientFrameSinkVideoCapturer> capturer_;
  std::unique_ptr<NamedFrameRing> ring_;
  std::unique_ptr<SharedTextures> textures_;
  uint32_t next_texture_ = 0;
  gfx::Size size_;
  window::PopupWatch popups_;
  std::unique_ptr<PopupCapture> popup_;
  // While a popup is open: the page's last picture, without it.
  std::vector<uint8_t> page_;
  // Where the popup is in the frame published last.
  core::frames::FrameRect drawn_;
  uint64_t frames_ = 0;
  double last_latency_ms_ = 0;
};

}  // namespace luzarix::capture

#endif  // LUZARIX_BROWSER_CAPTURE_PAGE_CAPTURE_H_
