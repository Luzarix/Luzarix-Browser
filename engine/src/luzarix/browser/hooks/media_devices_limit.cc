// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/media_devices_limit.h"

#include <map>
#include <string>
#include <utility>

#include "base/no_destructor.h"
#include "base/synchronization/lock.h"

namespace luzarix::hooks {

namespace {

struct ProcessDeviceTable {
  base::Lock lock;
  std::map<int, core::MediaDevicesModel> by_process;
};

ProcessDeviceTable& Table() {
  static base::NoDestructor<ProcessDeviceTable> table;
  return *table;
}

std::optional<core::MediaDevicesModel> DevicesOfProcess(int process_id) {
  ProcessDeviceTable& table = Table();
  base::AutoLock guard(table.lock);
  const auto found = table.by_process.find(process_id);
  if (found == table.by_process.end()) {
    return std::nullopt;
  }
  return found->second;
}

void Limit(const core::MediaDevicesModel& model,
           size_t type,
           blink::WebMediaDeviceInfoArray& devices) {
  if (type > static_cast<size_t>(core::MediaDeviceKind::kAudioOutput)) {
    return;
  }
  std::vector<std::string> ids;
  for (const blink::WebMediaDeviceInfo& device : devices) {
    ids.push_back(device.device_id);
  }
  const std::vector<bool> kept = core::KeptMediaDevices(
      ids, core::ModelDeviceCount(model,
                                  static_cast<core::MediaDeviceKind>(type)));
  blink::WebMediaDeviceInfoArray result;
  for (size_t i = 0; i < devices.size(); ++i) {
    if (kept[i]) {
      result.push_back(std::move(devices[i]));
    }
  }
  devices = std::move(result);
}

}  // namespace

void SetProcessMediaDevices(int process_id,
                            std::optional<core::MediaDevicesModel> devices) {
  ProcessDeviceTable& table = Table();
  base::AutoLock guard(table.lock);
  if (devices) {
    table.by_process[process_id] = *devices;
  } else {
    table.by_process.erase(process_id);
  }
}

void LimitMediaDevices(int process_id,
                       std::vector<blink::WebMediaDeviceInfoArray>& devices) {
  const std::optional<core::MediaDevicesModel> model =
      DevicesOfProcess(process_id);
  if (!model) {
    return;
  }
  for (size_t type = 0; type < devices.size(); ++type) {
    Limit(*model, type, devices[type]);
  }
}

void LimitMediaDevicesOfType(int process_id,
                             size_t type,
                             blink::WebMediaDeviceInfoArray& devices) {
  if (const std::optional<core::MediaDevicesModel> model =
          DevicesOfProcess(process_id)) {
    Limit(*model, type, devices);
  }
}

}  // namespace luzarix::hooks
