// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_DEV_TRACER_STEPS_H_
#define LUZARIX_BROWSER_DEV_TRACER_STEPS_H_

#include "base/files/file_path.h"
#include "base/values.h"

namespace luzarix::dev {

// Runs a `{"tracer": "<name>", "scope": "interactive" | "full", "repeat": N,
// "selectors": true}` step on the shown page: N page models one after another,
// then writes <output>/<name>.json with the last model and every model's
// phase times (spike A-08). Returns at once; the snapshots run on their own.
void StartTracerStep(const base::DictValue& step, const base::FilePath& output);

}  // namespace luzarix::dev

#endif  // LUZARIX_BROWSER_DEV_TRACER_STEPS_H_
