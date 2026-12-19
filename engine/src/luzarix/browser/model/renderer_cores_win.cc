// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include <windows.h>

#include <cstdint>
#include <utility>
#include <vector>

#include "luzarix/browser/model/renderer_cores.h"
#include "luzarix/core/cpu/processors.h"

namespace luzarix::model {

namespace {

// The host's physical cores in processor group 0 (the browser's), with the
// logical processors |offered| to the browser.
std::vector<core::HostCore> HostCores(DWORD_PTR offered) {
  DWORD length = 0;
  ::GetLogicalProcessorInformationEx(RelationProcessorCore, nullptr, &length);
  if (length == 0) {
    return {};
  }
  std::vector<uint64_t> buffer((length + sizeof(uint64_t) - 1) /
                               sizeof(uint64_t));
  auto* bytes = reinterpret_cast<uint8_t*>(buffer.data());
  if (!::GetLogicalProcessorInformationEx(
          RelationProcessorCore,
          reinterpret_cast<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX*>(bytes),
          &length)) {
    return {};
  }
  std::vector<core::HostCore> cores;
  for (DWORD at = 0; at < length;) {
    const auto* info =
        reinterpret_cast<const SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX*>(
            bytes + at);
    at += info->Size;
    const PROCESSOR_RELATIONSHIP& relation = info->Processor;
    if (relation.GroupCount == 0 || relation.GroupMask[0].Group != 0) {
      continue;
    }
    core::HostCore host{{}, relation.EfficiencyClass};
    for (int bit = 0; bit < 64; ++bit) {
      if (relation.GroupMask[0].Mask & offered & (DWORD_PTR{1} << bit)) {
        host.processors.push_back(bit);
      }
    }
    if (!host.processors.empty()) {
      cores.push_back(std::move(host));
    }
  }
  return cores;
}

}  // namespace

bool LimitProcessCores(base::ProcessHandle process, int cores, uint64_t start) {
  DWORD_PTR offered = 0;
  DWORD_PTR system = 0;
  if (cores <= 0 ||
      !::GetProcessAffinityMask(::GetCurrentProcess(), &offered, &system)) {
    return false;
  }
  const std::vector<int> picked =
      core::ChooseProcessors(HostCores(offered), cores, start);
  if (picked.empty()) {
    return false;
  }
  DWORD_PTR mask = 0;
  for (const int processor : picked) {
    mask |= DWORD_PTR{1} << processor;
  }
  return ::SetProcessAffinityMask(process, mask) != 0;
}

}  // namespace luzarix::model
