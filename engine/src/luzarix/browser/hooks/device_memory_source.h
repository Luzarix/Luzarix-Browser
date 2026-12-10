// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_DEVICE_MEMORY_SOURCE_H_
#define LUZARIX_BROWSER_HOOKS_DEVICE_MEMORY_SOURCE_H_

#include <optional>

namespace content {
class BrowserContext;
}

// navigator.deviceMemory of a browser context's device model, for the
// `Device-Memory` and `Sec-CH-Device-Memory` request headers that //content
// adds (row 3): content asks here with its context first and falls back to
// Chrome's own value. No dependency on content.
namespace luzarix::hooks {

using DeviceMemorySource =
    std::optional<float> (*)(content::BrowserContext* context);

// Installed once by the browser component at start.
void SetDeviceMemorySource(DeviceMemorySource source);

std::optional<float> DeviceMemoryFor(content::BrowserContext* context);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_DEVICE_MEMORY_SOURCE_H_
