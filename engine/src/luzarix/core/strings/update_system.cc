// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/strings/update_system.h"

namespace luzarix::core {

namespace {

constexpr std::string_view kWindows = "10.0.";

std::string WindowsUpdateOf(std::string_view host_version) {
  if (host_version.starts_with(kWindows)) {
    const size_t dot = host_version.find('.', kWindows.size());
    if (dot != std::string_view::npos) {
      return std::string(host_version.substr(dot + 1));
    }
  }
  return "1";
}

}  // namespace

UpdateSystem UpdateSystemOf(const DeviceModel& model,
                            std::string_view host_version) {
  const bool arm = model.os.arch == CpuArch::kArm64;
  const bool mac = model.os.name == OsName::kMacOs;
  UpdateSystem system{
      .os = mac ? "mac" : "win",
      .arch = arm ? "arm64" : (model.os.bitness == 32 ? "x86" : "x64"),
      .platform = mac ? "Mac OS X" : "Windows",
      .version = model.os.build,
      .machine = arm ? "arm64" : "x86_64",
  };
  if (!mac) {
    system.version = std::string(kWindows) + model.os.build + "." +
                     WindowsUpdateOf(host_version);
  }
  return system;
}

}  // namespace luzarix::core
