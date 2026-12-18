// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_HEAP_LIMIT_OBSERVER_H_
#define LUZARIX_RENDERER_HEAP_LIMIT_OBSERVER_H_

#include <cstdint>

#include "content/public/renderer/render_frame_observer.h"
#include "v8/include/v8-forward.h"

namespace luzarix::renderer {

// Lowers the JavaScript heap limit of a frame's isolate to the model's memory
// (row 3) when the frame's main-world script context is made: the model
// arrives over Mojo while no isolate is entered, so the main thread's isolate
// is reached here. Workers are limited at their start (Blink's hook). Lives as
// long as its frame.
class HeapLimitObserver : public content::RenderFrameObserver {
 public:
  explicit HeapLimitObserver(content::RenderFrame* render_frame);
  HeapLimitObserver(const HeapLimitObserver&) = delete;
  HeapLimitObserver& operator=(const HeapLimitObserver&) = delete;
  ~HeapLimitObserver() override;

 private:
  // content::RenderFrameObserver:
  void DidCreateScriptContext(v8::Local<v8::Context> context,
                              int32_t world_id) override;
  void OnDestruct() override;
};

}  // namespace luzarix::renderer

#endif  // LUZARIX_RENDERER_HEAP_LIMIT_OBSERVER_H_
