// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_TRACER_CHANGE_WATCH_H_
#define LUZARIX_RENDERER_TRACER_CHANGE_WATCH_H_

#include <cstdint>
#include <memory>

#include "base/functional/callback.h"
#include "base/memory/raw_ref.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "luzarix/common/mojom/tracer.mojom.h"
#include "mojo/public/cpp/bindings/pending_remote.h"
#include "mojo/public/cpp/bindings/remote.h"
#include "ui/gfx/geometry/point_f.h"

namespace content {
class RenderFrame;
}

namespace luzarix::renderer {

// Tells a listener that the document of a frame changed: compares, at a fixed
// interval, the numbers Blink itself counts its DOM and style changes with, and
// the scroll position. No mutation observer, no script, no forced layout: the
// page can neither see nor feel it.
class ChangeWatch {
 public:
  // |frame| outlives this. |gone| runs when nobody listens any more; it may
  // delete this.
  ChangeWatch(content::RenderFrame& frame,
              base::TimeDelta interval,
              mojo::PendingRemote<mojom::ChangeListener> listener,
              base::OnceClosure gone);
  ChangeWatch(const ChangeWatch&) = delete;
  ChangeWatch& operator=(const ChangeWatch&) = delete;
  ~ChangeWatch();

 private:
  struct State {
    bool operator==(const State&) const = default;

    uint64_t dom = 0;
    uint64_t style = 0;
    gfx::PointF scroll;
  };

  State Look() const;
  void Compare();

  const raw_ref<content::RenderFrame> frame_;
  State last_;
  mojo::Remote<mojom::ChangeListener> listener_;
  base::RepeatingTimer timer_;
};

}  // namespace luzarix::renderer

#endif  // LUZARIX_RENDERER_TRACER_CHANGE_WATCH_H_
