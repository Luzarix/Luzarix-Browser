// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/strings/client_hints.h"

#include <array>
#include <cstdlib>

namespace luzarix::core {

namespace {

constexpr std::array<const char*, 11> kGreaseChars = {
    " ", "(", ":", "-", ".", "/", ")", ";", "=", "?", "_"};
constexpr std::array<const char*, 3> kGreaseVersions = {"8", "99", "24"};
constexpr int kOrders[6][3] = {{0, 1, 2}, {0, 2, 1}, {1, 0, 2},
                               {1, 2, 0}, {2, 0, 1}, {2, 1, 0}};

// Windows builds and the API contract version Chrome reports for them.
struct WindowsVersion {
  int build;
  const char* platform_version;
};
constexpr WindowsVersion kWindowsVersions[] = {
    {10240, "1.0.0"},  {10586, "2.0.0"},  {14393, "3.0.0"},
    {15063, "4.0.0"},  {16299, "5.0.0"},  {17134, "6.0.0"},
    {17763, "7.0.0"},  {18362, "8.0.0"},  {19041, "10.0.0"},
    {22000, "14.0.0"}, {22621, "15.0.0"}, {26100, "19.0.0"},
};

}  // namespace

std::vector<BrandVersion> BrandList(const DeviceModel& model,
                                    bool full_versions) {
  const int seed = EngineMajorVersion(model);
  const std::string major = std::to_string(seed);
  const std::string grease_brand =
      std::string("Not") + kGreaseChars[seed % kGreaseChars.size()] + "A" +
      kGreaseChars[(seed + 1) % kGreaseChars.size()] + "Brand";
  std::string grease_version = kGreaseVersions[seed % kGreaseVersions.size()];
  std::string version = major;
  if (full_versions) {
    grease_version += ".0.0.0";
    version = model.engine_version;
  }
  std::vector<BrandVersion> list(3);
  const int* order = kOrders[seed % 6];
  list[order[0]] = {grease_brand, grease_version};
  list[order[1]] = {"Chromium", version};
  list[order[2]] = {"Google Chrome", version};
  return list;
}

std::string SecChUa(const std::vector<BrandVersion>& brands) {
  std::string out;
  for (const BrandVersion& entry : brands) {
    if (!out.empty()) {
      out += ", ";
    }
    out += "\"" + entry.brand + "\";v=\"" + entry.version + "\"";
  }
  return out;
}

std::string ChPlatform(const DeviceModel& model) {
  return model.os.name == OsName::kMacOs ? "macOS" : "Windows";
}

std::string ChPlatformVersion(const DeviceModel& model) {
  if (model.os.name == OsName::kMacOs) {
    return model.os.build;
  }
  const int build = std::atoi(model.os.build.c_str());
  const char* found = "0.0.0";
  for (const WindowsVersion& entry : kWindowsVersions) {
    if (build >= entry.build) {
      found = entry.platform_version;
    }
  }
  return found;
}

std::string ChArch(const DeviceModel& model) {
  return model.os.arch == CpuArch::kArm64 ? "arm" : "x86";
}

std::string ChBitness(const DeviceModel& model) {
  return model.os.bitness == 32 ? "32" : "64";
}

}  // namespace luzarix::core
