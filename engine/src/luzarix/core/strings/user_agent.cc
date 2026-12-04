// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/strings/user_agent.h"

namespace luzarix::core {

namespace {

constexpr char kPrefix[] = "Mozilla/";

std::string PlatformPart(const DeviceModel& model) {
  if (model.os.name == OsName::kMacOs) {
    return "Macintosh; Intel Mac OS X 10_15_7";
  }
  return "Windows NT 10.0; Win64; x64";
}

}  // namespace

std::string UserAgent(const DeviceModel& model) {
  return std::string(kPrefix) + AppVersion(model);
}

std::string AppVersion(const DeviceModel& model) {
  return "5.0 (" + PlatformPart(model) +
         ") AppleWebKit/537.36 (KHTML, like Gecko) Chrome/" +
         std::to_string(EngineMajorVersion(model)) +
         ".0.0.0 Safari/537.36";
}

std::string NavigatorPlatform(const DeviceModel& model) {
  return model.os.name == OsName::kMacOs ? "MacIntel" : "Win32";
}

std::string NavigatorVendor() {
  return "Google Inc.";
}

}  // namespace luzarix::core
