// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/media/media_devices.h"

#include <string>
#include <vector>

namespace luzarix::core {

namespace {

// media::AudioDeviceDescription::kDefaultDeviceId and
// kCommunicationsDeviceId: entries that stand for another device.
bool IsAliasEntry(const std::string& device_id) {
  return device_id == "default" || device_id == "communications";
}

}  // namespace

int ModelDeviceCount(const MediaDevicesModel& model, MediaDeviceKind kind) {
  switch (kind) {
    case MediaDeviceKind::kAudioInput:
      return model.microphones;
    case MediaDeviceKind::kVideoInput:
      return model.cameras;
    case MediaDeviceKind::kAudioOutput:
      return model.speakers;
  }
  return 0;
}

std::vector<bool> KeptMediaDevices(const std::vector<std::string>& device_ids,
                                   int count) {
  std::vector<bool> kept(device_ids.size(), false);
  int devices = 0;
  for (size_t i = 0; i < device_ids.size(); ++i) {
    if (!IsAliasEntry(device_ids[i]) && devices < count) {
      kept[i] = true;
      ++devices;
    }
  }
  for (size_t i = 0; i < device_ids.size(); ++i) {
    if (IsAliasEntry(device_ids[i])) {
      kept[i] = devices > 0;
    }
  }
  return kept;
}

}  // namespace luzarix::core
