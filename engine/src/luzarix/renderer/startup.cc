// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/startup.h"

#include "base/no_destructor.h"
#include "content/public/renderer/render_thread.h"
#include "luzarix/renderer/heap_limit_observer.h"
#include "luzarix/renderer/model_receiver.h"
#include "luzarix/renderer/tracer/tracer_agent.h"

namespace luzarix::renderer {

void OnRenderThreadStarted() {
  static base::NoDestructor<ModelReceiver> receiver;
  content::RenderThread::Get()->AddObserver(receiver.get());
}

void OnRenderFrameCreated(content::RenderFrame* render_frame) {
  // Owned by the frame: each deletes itself when the frame goes.
  new TracerAgent(render_frame);
  new HeapLimitObserver(render_frame);
}

}  // namespace luzarix::renderer
