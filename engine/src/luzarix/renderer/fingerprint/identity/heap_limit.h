// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_IDENTITY_HEAP_LIMIT_H_
#define LUZARIX_RENDERER_FINGERPRINT_IDENTITY_HEAP_LIMIT_H_

namespace v8 {
class Isolate;
}

namespace luzarix::fingerprint {

// performance.memory's jsHeapSizeLimit and the point where a page runs out of
// JavaScript heap follow the model's memory (row 3): lowers |isolate|'s
// old-generation limit to what V8 gives a device with that much memory. It
// never raises it: the model never claims more memory than the host has. Call
// on the isolate's own thread — the main isolate when the model arrives, each
// worker isolate when it starts.
void LimitHeapToModel(v8::Isolate* isolate);

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_IDENTITY_HEAP_LIMIT_H_
