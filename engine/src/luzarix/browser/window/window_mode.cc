// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/window/window_mode.h"

#include <atomic>
#include <string>

#include "base/command_line.h"
#include "base/strings/string_number_conversions.h"

namespace luzarix::window {

namespace {

constexpr int kDefaultRefreshRate = 60;
constexpr int kMinRefreshRate = 24;
constexpr int kMaxRefreshRate = 360;

WindowMode ReadWindowMode() {
  const base::CommandLine* command_line =
      base::CommandLine::ForCurrentProcess();
  return command_line->GetSwitchValueASCII(kWindowSwitch) == kOffscreenValue
             ? WindowMode::kOffscreen
             : WindowMode::kVisible;
}

constinit std::atomic<int> g_model_rate{0};

}  // namespace

void SetModelRefreshRate(int hz) {
  g_model_rate.store(hz, std::memory_order_release);
}

WindowMode CurrentWindowMode() {
  static const WindowMode mode = ReadWindowMode();
  return mode;
}

bool IsOffscreen() {
  return CurrentWindowMode() == WindowMode::kOffscreen;
}

int ModelRefreshRate() {
  int rate = g_model_rate.load(std::memory_order_acquire);
  if (rate >= kMinRefreshRate && rate <= kMaxRefreshRate) {
    return rate;
  }
  const std::string value =
      base::CommandLine::ForCurrentProcess()->GetSwitchValueASCII(
          kRefreshRateSwitch);
  if (!base::StringToInt(value, &rate) || rate < kMinRefreshRate ||
      rate > kMaxRefreshRate) {
    return kDefaultRefreshRate;
  }
  return rate;
}

}  // namespace luzarix::window
