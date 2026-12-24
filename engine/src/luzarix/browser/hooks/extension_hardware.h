// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_EXTENSION_HARDWARE_H_
#define LUZARIX_BROWSER_HOOKS_EXTENSION_HARDWARE_H_

#include "base/values.h"

namespace content {
class BrowserContext;
}

// The computer an extension reads (chrome.system.cpu, chrome.system.memory)
// is the one the profile's pages see (row 3): the answers Chrome is about to
// give are changed to the context's device model. No dependency on content.
namespace luzarix::hooks {

struct ExtensionHardware {
  int cpu_cores = 0;
  int memory_gb = 0;
};

// The model's hardware of a context; cpu_cores or memory_gb of 0: native.
using ExtensionHardwareSource =
    ExtensionHardware (*)(content::BrowserContext* context);

// Installed once by the browser component at start.
void SetExtensionHardwareSource(ExtensionHardwareSource source);

// |info|: a CpuInfo of chrome.system.cpu.getInfo().
void ApplyModelProcessors(content::BrowserContext* context,
                          base::DictValue& info);

// |info|: a MemoryInfo of chrome.system.memory.getInfo().
void ApplyModelMemory(content::BrowserContext* context, base::DictValue& info);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_EXTENSION_HARDWARE_H_
