// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_TRACER_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_TRACER_HANDLERS_H_

#include <string_view>

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"
#include "luzarix/browser/tracer/snapshot.h"

namespace luzarix::control {

// Whether |method| belongs to the `tracer` group of lba/1.
bool IsTracerMethod(std::string_view method);

// Serves `tracer.snapshot` (the lbt/1 page model of a page or of a node in it,
// as JSON, with a revision that grows per page), `tracer.query` and
// `tracer.at_point`, `tracer.watch` and `tracer.unwatch` (`tracer.changed`
// events). `tracer.diff` is the service's own, made of two snapshots.
void DispatchTracerMethod(ContextRegistry& registry,
                          std::string_view method,
                          const base::DictValue& params,
                          RpcReplyCallback reply,
                          RpcErrorCallback fail);

// Answers a call whose snapshot could not be taken.
void ReportProblem(tracer::SnapshotProblem problem, RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_TRACER_HANDLERS_H_
