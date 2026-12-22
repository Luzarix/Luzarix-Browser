// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_AI_ON_DEVICE_MODEL_H_
#define LUZARIX_CORE_AI_ON_DEVICE_MODEL_H_

#include <array>
#include <cstdint>

#include "luzarix/core/device_model.h"

namespace luzarix::core {

// Whether Chrome 159 offers its on-device model (Gemini Nano behind
// LanguageModel, Summarizer, Writer, Rewriter and Proofreader) on the claimed
// hardware (WU-B2-22). Chrome runs it on a GPU with more than 4 GiB of video
// memory, or on the CPU of a 64-bit system with at least 15000 MiB of memory
// and 4 logical processors (services/on_device_model/public/cpp/cpu.cc).
// Elsewhere every one of them is "unavailable" with the reason "not eligible".
bool OnDeviceModelEligible(const DeviceModel& model);

// The share (0 to 1) of the model's download a page started that has arrived
// after |seconds|. The model is about 4 GB; the profile's |seed| picks its
// connection's rate (3 to 24 MB/s) and the share where this download stalls
// (4 to 60 %), so one profile repeats its download and two profiles differ.
double OnDeviceModelDownloadedShare(const std::array<uint8_t, 32>& seed,
                                    double seconds);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_AI_ON_DEVICE_MODEL_H_
