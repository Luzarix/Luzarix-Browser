// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_OFFSCREEN_BEGIN_FRAMES_H_
#define LUZARIX_BROWSER_WINDOW_OFFSCREEN_BEGIN_FRAMES_H_

#include <cstdint>
#include <memory>
#include <optional>

#include "base/memory/raw_ptr.h"
#include "base/memory/weak_ptr.h"
#include "base/time/time.h"
#include "components/viz/common/frame_sinks/begin_frame_source.h"
#include "luzarix/browser/window/frame_clock.h"
#include "mojo/public/cpp/bindings/associated_receiver_set.h"
#include "services/viz/privileged/mojom/compositing/external_begin_frame_controller.mojom.h"
#include "ui/compositor/compositor.h"

namespace viz {
struct BeginFrameAck;
}

namespace luzarix::window {

// BeginFrames of an offscreen window: issued by the browser at the refresh
// rate of the device model (plan §7.2) instead of the host monitor's vsync, so
// requestAnimationFrame runs at the model's rate whatever the host shows.
// viz asks for frames only while something animates; without requests the
// clock stops, so an idle window costs nothing.
class OffscreenBeginFrames
    : public ui::ExternalBeginFrameControllerClientFactory,
      public viz::mojom::ExternalBeginFrameControllerClient {
 public:
  // Attaches to |compositor| in offscreen mode (null otherwise). The
  // compositor must have been created with external BeginFrame control and
  // must outlive the result.
  static std::unique_ptr<OffscreenBeginFrames> AttachIfOffscreen(
      ui::Compositor* compositor);

  OffscreenBeginFrames(ui::Compositor* compositor, base::TimeDelta interval);
  OffscreenBeginFrames(const OffscreenBeginFrames&) = delete;
  OffscreenBeginFrames& operator=(const OffscreenBeginFrames&) = delete;
  ~OffscreenBeginFrames() override;

  // ui::ExternalBeginFrameControllerClientFactory:
  mojo::PendingAssociatedRemote<viz::mojom::ExternalBeginFrameControllerClient>
  CreateExternalBeginFrameControllerClient() override;

  // viz::mojom::ExternalBeginFrameControllerClient:
  void SetNeedsBeginFrame(bool needs_begin_frames) override;
  void NeedsBeginFrameWithId(int64_t display_id,
                             bool needs_begin_frames) override;
  void SetPreferredInterval(base::TimeDelta interval) override;

 private:
  void OnTick(base::TimeTicks frame_time);
  void Issue(base::TimeTicks frame_time);
  void OnAck(const viz::BeginFrameAck& ack);

  const raw_ptr<ui::Compositor> compositor_;
  const uint64_t source_id_;
  FrameClock clock_;
  viz::BeginFrameSource::BeginFrameArgsGenerator args_generator_;
  // viz takes one BeginFrame at a time. A tick that comes while the previous
  // frame is unanswered waits here and is issued, with its own time, as soon
  // as the answer arrives within that tick's interval (viz answers when the
  // display has drawn, often right at the next tick); later, it is dropped,
  // as a display skips a vsync.
  bool awaiting_ack_ = false;
  std::optional<base::TimeTicks> waiting_tick_;
  mojo::AssociatedReceiverSet<viz::mojom::ExternalBeginFrameControllerClient>
      receivers_;
  base::WeakPtrFactory<OffscreenBeginFrames> weak_factory_{this};
};

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_OFFSCREEN_BEGIN_FRAMES_H_
