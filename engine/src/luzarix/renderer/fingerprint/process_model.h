// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_FINGERPRINT_PROCESS_MODEL_H_
#define LUZARIX_RENDERER_FINGERPRINT_PROCESS_MODEL_H_

#include <string_view>

#include "luzarix/core/device_model.h"

// Values of the fingerprint surfaces in a renderer process. Blink's hooks
// call the functions of this folder; it depends on //base, V8's headers and
// the core only, never on content.
namespace luzarix::fingerprint {

// Stores the device model of this renderer process's profile (a renderer
// process serves one browser context). The browser delivers it once, before
// the process creates any frame or worker (//luzarix/renderer); until then,
// and in a process without a model, every surface stays Chrome's own. Main
// thread; a second call is ignored.
void SetProcessModel(core::DeviceModel model);

// The model when |surface| (a name of docs/reference/surfaces.md) follows it, else
// nullptr. Any thread.
const core::DeviceModel* ModelFor(std::string_view surface);

}  // namespace luzarix::fingerprint

#endif  // LUZARIX_RENDERER_FINGERPRINT_PROCESS_MODEL_H_
