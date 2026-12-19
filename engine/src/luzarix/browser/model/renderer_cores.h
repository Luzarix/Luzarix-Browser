// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_RENDERER_CORES_H_
#define LUZARIX_BROWSER_MODEL_RENDERER_CORES_H_

#include <cstdint>

#include "base/process/process_handle.h"

namespace content {
class RenderProcessHost;
}

namespace luzarix::model {

// Worker scaling follows navigator.hardwareConcurrency (row 3, owner
// requirement 2026-12-04: behaviour follows the claim): every launch of
// |host|'s renderer process runs on |cores| logical processors of the host. A
// page timing its workers then sees as many cores as it is told; the model
// never claims more than the host has, so nothing is ever widened. |start|
// (from the profile's seed) places the profile on the cores
// (core::ChooseProcessors).
void BindRendererCores(content::RenderProcessHost* host,
                       int cores,
                       uint64_t start);

// Restricts |process| to |cores| logical processors of the host, whole cores
// from |start| on; false when the platform cannot or |cores| covers them all.
bool LimitProcessCores(base::ProcessHandle process, int cores, uint64_t start);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_RENDERER_CORES_H_
