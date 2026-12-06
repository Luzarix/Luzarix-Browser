// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_FRAME_CLOCK_H_
#define LUZARIX_BROWSER_WINDOW_FRAME_CLOCK_H_

#include <cstdint>

#include "base/functional/callback.h"
#include "base/time/time.h"
#include "base/timer/timer.h"

namespace luzarix::window {

// The vsync of a display that does not exist: ticks at a fixed interval, each
// tick stamped with its ideal time (timebase + n * interval), so frame times
// stay evenly spaced even when a task runs a little late.
class FrameClock {
 public:
  using TickCallback = base::RepeatingCallback<void(base::TimeTicks)>;

  FrameClock(base::TimeDelta interval, TickCallback on_tick);
  FrameClock(const FrameClock&) = delete;
  FrameClock& operator=(const FrameClock&) = delete;
  ~FrameClock();

  // Ticks from the next ideal time on; does nothing when already running.
  void Start();
  // No more ticks until Start().
  void Stop();

  base::TimeDelta interval() const { return interval_; }
  base::TimeTicks timebase() const { return timebase_; }
  bool running() const { return running_; }

 private:
  // The first ideal tick time after |now|.
  base::TimeTicks NextTickAfter(base::TimeTicks now) const;
  void Schedule();
  void Tick();

  const base::TimeDelta interval_;
  const base::TimeTicks timebase_;
  const TickCallback on_tick_;
  base::DeadlineTimer timer_;
  base::TimeTicks next_tick_;
  bool running_ = false;
};

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_FRAME_CLOCK_H_
