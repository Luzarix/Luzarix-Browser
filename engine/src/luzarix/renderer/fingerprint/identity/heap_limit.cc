// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/fingerprint/identity/heap_limit.h"

#include <cstddef>
#include <cstdint>

#include "luzarix/renderer/fingerprint/process_model.h"
#include "v8/include/v8-isolate.h"

namespace luzarix::fingerprint {

namespace {

constexpr uint64_t kGiB = uint64_t{1} << 30;

// Only here so that removing it sets the limit (V8's way to lower the limit
// of a running isolate); it never changes a limit itself.
size_t KeepLimit(void* /*data*/, size_t current, size_t /*initial*/) {
  return current;
}

}  // namespace

void LimitHeapToModel(v8::Isolate* isolate) {
  const core::DeviceModel* model = ModelFor("hardware");
  if (!isolate || !model || model->memory_gb <= 0) {
    return;
  }
  v8::ResourceConstraints claimed;
  claimed.ConfigureDefaults(static_cast<uint64_t>(model->memory_gb) * kGiB,
                            /*virtual_memory_limit=*/0);
  isolate->AddNearHeapLimitCallback(&KeepLimit, nullptr);
  isolate->RemoveNearHeapLimitCallback(
      &KeepLimit, claimed.max_old_generation_size_in_bytes());
}

}  // namespace luzarix::fingerprint
