// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/heap_limit_observer.h"

#include "luzarix/renderer/fingerprint/identity/heap_limit.h"
#include "v8/include/v8-context.h"

namespace luzarix::renderer {

namespace {

// The main world (Blink's DOMWrapperWorld::kMainWorldId).
constexpr int32_t kMainWorldId = 0;

}  // namespace

HeapLimitObserver::HeapLimitObserver(content::RenderFrame* render_frame)
    : content::RenderFrameObserver(render_frame) {}

HeapLimitObserver::~HeapLimitObserver() = default;

void HeapLimitObserver::DidCreateScriptContext(v8::Local<v8::Context> context,
                                               int32_t world_id) {
  if (world_id == kMainWorldId) {
    fingerprint::LimitHeapToModel(context->GetIsolate());
  }
}

void HeapLimitObserver::OnDestruct() {
  delete this;
}

}  // namespace luzarix::renderer
