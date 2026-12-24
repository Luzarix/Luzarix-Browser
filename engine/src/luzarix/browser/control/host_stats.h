// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_HOST_STATS_H_
#define LUZARIX_BROWSER_CONTROL_HOST_STATS_H_

#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// `host.stats`: every process of this host with its kind, its private memory
// and its processor use over one second (100 = one core), a renderer with the
// profile of its context. Replies after that second.
void CollectHostStats(const ContextRegistry& contexts, RpcReplyCallback reply);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_HOST_STATS_H_
