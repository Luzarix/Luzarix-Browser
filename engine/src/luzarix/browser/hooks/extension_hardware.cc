// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/extension_hardware.h"

#include <atomic>
#include <cmath>
#include <optional>

namespace luzarix::hooks {

namespace {

constexpr double kGiB = 1024.0 * 1024.0 * 1024.0;

constinit std::atomic<ExtensionHardwareSource> g_source{nullptr};

ExtensionHardware HardwareOf(content::BrowserContext* context) {
  const ExtensionHardwareSource source =
      g_source.load(std::memory_order_acquire);
  return source ? source(context) : ExtensionHardware();
}

}  // namespace

void SetExtensionHardwareSource(ExtensionHardwareSource source) {
  g_source.store(source, std::memory_order_release);
}

void ApplyModelProcessors(content::BrowserContext* context,
                          base::DictValue& info) {
  const int cores = HardwareOf(context).cpu_cores;
  if (cores <= 0) {
    return;
  }
  info.Set("numOfProcessors", cores);
  base::ListValue* processors = info.FindList("processors");
  // The model never claims more cores than the computer has.
  if (processors && processors->size() > static_cast<size_t>(cores)) {
    processors->erase(processors->begin() + cores, processors->end());
  }
}

void ApplyModelMemory(content::BrowserContext* context, base::DictValue& info) {
  const int memory_gb = HardwareOf(context).memory_gb;
  const std::optional<double> capacity = info.FindDouble("capacity");
  const std::optional<double> available = info.FindDouble("availableCapacity");
  if (memory_gb <= 0 || !capacity || !available || *capacity <= 0) {
    return;
  }
  // Windows reports the installed memory without the part the hardware keeps:
  // that part stays the computer's own, the installed memory is the model's.
  const double reserved = std::ceil(*capacity / kGiB) * kGiB - *capacity;
  const double claimed = memory_gb * kGiB - reserved;
  info.Set("capacity", claimed);
  info.Set("availableCapacity", std::floor(*available * (claimed / *capacity)));
}

}  // namespace luzarix::hooks
