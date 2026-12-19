// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_MEDIA_DEVICES_LIMIT_H_
#define LUZARIX_BROWSER_HOOKS_MEDIA_DEVICES_LIMIT_H_

#include <cstddef>
#include <optional>
#include <vector>

#include "luzarix/core/media/media_devices.h"
#include "third_party/blink/public/common/mediastream/media_devices.h"

// enumerateDevices() of a renderer process's device model (row 15): content's
// MediaDevicesManager gives a page at most as many devices of each kind as
// the model has. A renderer process serves one browser context; the browser
// component sets each process's counts before it launches. No dependency on
// content.
namespace luzarix::hooks {

// nullopt: the process sees the host's devices.
void SetProcessMediaDevices(int process_id,
                            std::optional<core::MediaDevicesModel> devices);

// |devices| is indexed by blink.mojom.MediaDeviceType, as Chrome translated
// them for the page.
void LimitMediaDevices(int process_id,
                       std::vector<blink::WebMediaDeviceInfoArray>& devices);

// One kind (a blink.mojom.MediaDeviceType value), for device change events.
void LimitMediaDevicesOfType(int process_id,
                             size_t type,
                             blink::WebMediaDeviceInfoArray& devices);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_MEDIA_DEVICES_LIMIT_H_
