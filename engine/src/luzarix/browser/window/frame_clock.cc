// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/frame_clock.h"

#include <utility>

#include "base/functional/bind.h"
#include "base/time/time.h"

namespace luzarix::window {

FrameClock::FrameClock(base::TimeDelta interval, TickCallback on_tick)
    : interval_(interval),
      timebase_(base::TimeTicks::Now()),
      on_tick_(std::move(on_tick)) {}

FrameClock::~FrameClock() = default;

void FrameClock::Start() {
  if (running_) {
    return;
  }
  running_ = true;
  next_tick_ = NextTickAfter(base::TimeTicks::Now());
  Schedule();
}

void FrameClock::Stop() {
  running_ = false;
  timer_.Stop();
}

base::TimeTicks FrameClock::NextTickAfter(base::TimeTicks now) const {
  const int64_t elapsed = (now - timebase_).IntDiv(interval_);
  return timebase_ + interval_ * (elapsed + 1);
}

void FrameClock::Schedule() {
  // Precise: the default policy may round the delay to the coarse system
  // timer (15.6 ms on Windows), which would halve a 60 Hz clock.
  timer_.Start(FROM_HERE, next_tick_,
               base::BindOnce(&FrameClock::Tick, base::Unretained(this)),
               base::subtle::DelayPolicy::kPrecise);
}

void FrameClock::Tick() {
  const base::TimeTicks frame_time = next_tick_;
  // A late task skips the ticks it missed, as a display keeps its vsync.
  next_tick_ = NextTickAfter(base::TimeTicks::Now());
  Schedule();
  on_tick_.Run(frame_time);
}

}  // namespace luzarix::window
