// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_MEDIA_PROTECTED_VIDEO_H_
#define LUZARIX_CORE_MEDIA_PROTECTED_VIDEO_H_

#include <cstdint>
#include <string_view>

#include "luzarix/core/device_model.h"

namespace luzarix::core {

// The PCI device number in ANGLE's renderer string for Direct3D 11,
// "(0x00002184)"; 0 when the string names none.
uint32_t DeviceNumberOfRenderer(std::string_view unmasked_renderer);

// Whether Google Chrome on the claimed computer offers pages PlayReady with
// hardware protection (row 17, WU-B2-23). Chrome registers it on Windows 11 on
// x64 only (chrome/common/media/cdm_registration.cc) and turns it off on the
// graphics cards its driver bug list names; Windows itself needs a card with a
// protected decoder, for NVIDIA Pascal and newer.
bool OffersHardwareProtectedVideo(const DeviceModel& model);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_MEDIA_PROTECTED_VIDEO_H_
