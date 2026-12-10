// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include <windows.h>

#include "luzarix/browser/model/renderer_cores.h"

namespace luzarix::model {

bool LimitProcessCores(base::ProcessHandle process, int cores) {
  DWORD_PTR offered = 0;
  DWORD_PTR system = 0;
  if (cores <= 0 ||
      !::GetProcessAffinityMask(::GetCurrentProcess(), &offered, &system)) {
    return false;
  }
  DWORD_PTR mask = 0;
  int taken = 0;
  for (int bit = 0; bit < 64 && taken < cores; ++bit) {
    const DWORD_PTR processor = DWORD_PTR{1} << bit;
    if (offered & processor) {
      mask |= processor;
      ++taken;
    }
  }
  if (taken < cores || mask == offered) {
    return false;
  }
  return ::SetProcessAffinityMask(process, mask) != 0;
}

}  // namespace luzarix::model
