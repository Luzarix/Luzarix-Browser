// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/offscreen_begin_frames.h"

#include "base/atomic_sequence_num.h"
#include "base/check.h"
#include "base/functional/bind.h"
#include "base/time/time.h"
#include "components/viz/common/frame_sinks/begin_frame_args.h"
#include "luzarix/browser/window/window_mode.h"

namespace luzarix::window {

namespace {

// Source ids of the BeginFrameArgs we issue: non-zero, so they never collide
// with the default original source id (0) of viz's ExternalBeginFrameSource.
uint64_t AllocateSourceId() {
  static base::AtomicSequenceNumber counter;
  return static_cast<uint64_t>(counter.GetNext()) + 1;
}

}  // namespace

// static
std::unique_ptr<OffscreenBeginFrames> OffscreenBeginFrames::AttachIfOffscreen(
    ui::Compositor* compositor) {
  if (!IsOffscreen()) {
    return nullptr;
  }
  CHECK(compositor->use_external_begin_frame_control());
  return std::make_unique<OffscreenBeginFrames>(
      compositor, base::Hertz(ModelRefreshRate()));
}

OffscreenBeginFrames::OffscreenBeginFrames(ui::Compositor* compositor,
                                           base::TimeDelta interval)
    : compositor_(compositor),
      source_id_(AllocateSourceId()),
      clock_(interval,
             base::BindRepeating(&OffscreenBeginFrames::OnTick,
                                 base::Unretained(this))) {
  compositor_->SetExternalBeginFrameControllerClientFactory(this);
  // Late joiners must not hold the frame back (as on Linux platform windows).
  compositor_->set_wait_for_all_frame_sinks(false);
  compositor_->SetDisplayVSyncParameters(clock_.timebase(), interval);
}

OffscreenBeginFrames::~OffscreenBeginFrames() {
  compositor_->SetExternalBeginFrameControllerClientFactory(nullptr);
}

mojo::PendingAssociatedRemote<viz::mojom::ExternalBeginFrameControllerClient>
OffscreenBeginFrames::CreateExternalBeginFrameControllerClient() {
  receivers_.Clear();
  awaiting_ack_ = false;
  waiting_tick_.reset();
  mojo::PendingAssociatedRemote<viz::mojom::ExternalBeginFrameControllerClient>
      remote;
  receivers_.Add(this, remote.InitWithNewEndpointAndPassReceiver());
  // The first frame waits in the compositor until viz binds the controller.
  clock_.Start();
  return remote;
}

void OffscreenBeginFrames::SetNeedsBeginFrame(bool needs_begin_frames) {
  if (needs_begin_frames) {
    clock_.Start();
  } else {
    clock_.Stop();
  }
}

void OffscreenBeginFrames::NeedsBeginFrameWithId(int64_t display_id,
                                                 bool needs_begin_frames) {
  SetNeedsBeginFrame(needs_begin_frames);
}

void OffscreenBeginFrames::SetPreferredInterval(base::TimeDelta interval) {
  // The model's display has one refresh rate; content asking for a lower one
  // (video) is handled by viz's frame interval decider, as on a real display.
}

void OffscreenBeginFrames::OnTick(base::TimeTicks frame_time) {
  if (awaiting_ack_) {
    waiting_tick_ = frame_time;
    return;
  }
  Issue(frame_time);
}

void OffscreenBeginFrames::Issue(base::TimeTicks frame_time) {
  const base::TimeDelta interval = clock_.interval();
  viz::BeginFrameArgs args = args_generator_.GenerateBeginFrameArgs(
      source_id_, frame_time, frame_time + interval, interval, interval);
  awaiting_ack_ = true;
  compositor_->IssueExternalBeginFrame(
      args,
      base::BindOnce(&OffscreenBeginFrames::OnAck, weak_factory_.GetWeakPtr()));
}

void OffscreenBeginFrames::OnAck(const viz::BeginFrameAck& ack) {
  awaiting_ack_ = false;
  const std::optional<base::TimeTicks> waiting = waiting_tick_;
  waiting_tick_.reset();
  if (waiting && clock_.running() &&
      base::TimeTicks::Now() < *waiting + clock_.interval()) {
    Issue(*waiting);
  }
}

}  // namespace luzarix::window
