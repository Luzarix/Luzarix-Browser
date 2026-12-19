// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_MEDIA_MEDIA_DEVICES_H_
#define LUZARIX_CORE_MEDIA_MEDIA_DEVICES_H_

#include <cstddef>
#include <string>
#include <vector>

namespace luzarix::core {

// How many devices of each kind the device has (lbp/1 device.media_devices,
// row 15).
struct MediaDevicesModel {
  int cameras = 1;
  int microphones = 1;
  int speakers = 1;
};

// The kinds in the order of Chrome's blink.mojom.MediaDeviceType.
enum class MediaDeviceKind : size_t {
  kAudioInput = 0,
  kVideoInput = 1,
  kAudioOutput = 2,
};

int ModelDeviceCount(const MediaDevicesModel& model, MediaDeviceKind kind);

// Which entries of an enumeration Chrome is about to give a page (device ids
// in Chrome's order, empty before the page has permission) stay on the
// model's device: the first |count| devices, and Windows' "default" and
// "communications" entries while a device of the kind stays. Devices are
// only ever hidden, never invented: a device the host lacks could not be
// opened (as hardware, the claim never exceeds the host).
std::vector<bool> KeptMediaDevices(const std::vector<std::string>& device_ids,
                                   int count);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_MEDIA_MEDIA_DEVICES_H_
