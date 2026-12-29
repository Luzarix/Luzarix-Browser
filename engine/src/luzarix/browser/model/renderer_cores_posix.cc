// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/renderer_cores.h"

namespace luzarix::model {

// macOS offers no hard processor affinity (only scheduling hints): the
// macOS port decides how its renderers follow the claimed cores.
bool LimitProcessCores(base::ProcessHandle /*process*/,
                       int /*cores*/,
                       uint64_t /*start*/) {
  return false;
}

}  // namespace luzarix::model
