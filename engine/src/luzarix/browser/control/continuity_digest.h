// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CONTINUITY_DIGEST_H_
#define LUZARIX_BROWSER_CONTROL_CONTINUITY_DIGEST_H_

#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace luzarix::control {

// Computes the `ContinuityDigest` (`contexts.digest` over `lbc/1`, plan §4.6)
// of an open profile context without exposing cookie or storage values.
void ComputeContinuityDigest(OpenContext& context,
                             RpcReplyCallback reply,
                             RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CONTINUITY_DIGEST_H_
