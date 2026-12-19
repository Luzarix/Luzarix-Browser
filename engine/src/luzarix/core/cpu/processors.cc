// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/cpu/processors.h"

#include <algorithm>
#include <functional>
#include <set>

namespace luzarix::core {

namespace {

size_t ProcessorsOf(const std::vector<HostCore>& cores,
                    const std::vector<size_t>& members) {
  size_t count = 0;
  for (const size_t member : members) {
    count += cores[member].processors.size();
  }
  return count;
}

// |need| processors of the cores |members| (fewer than they hold), whole
// cores from the one |start| selects on.
void PickFrom(const std::vector<HostCore>& cores,
              std::vector<size_t> members,
              size_t need,
              uint64_t start,
              std::vector<int>& picked) {
  if (members.size() > 1 && members.front() == 0 &&
      ProcessorsOf(cores, members) - cores[0].processors.size() >= need) {
    members.erase(members.begin());
  }
  const size_t target = picked.size() + need;
  for (size_t i = 0; i < members.size() && picked.size() < target; ++i) {
    const HostCore& core = cores[members[(start + i) % members.size()]];
    for (const int processor : core.processors) {
      if (picked.size() == target) {
        break;
      }
      picked.push_back(processor);
    }
  }
}

}  // namespace

std::vector<int> ChooseProcessors(const std::vector<HostCore>& cores,
                                  int wanted,
                                  uint64_t start) {
  std::vector<size_t> all(cores.size());
  for (size_t i = 0; i < cores.size(); ++i) {
    all[i] = i;
  }
  if (wanted <= 0 || static_cast<size_t>(wanted) >= ProcessorsOf(cores, all)) {
    return {};
  }
  std::set<int, std::greater<>> classes;
  for (const HostCore& core : cores) {
    classes.insert(core.efficiency);
  }
  std::vector<int> picked;
  for (const int efficiency : classes) {
    std::vector<size_t> members;
    for (size_t i = 0; i < cores.size(); ++i) {
      if (cores[i].efficiency == efficiency) {
        members.push_back(i);
      }
    }
    const size_t need = static_cast<size_t>(wanted) - picked.size();
    if (need == 0) {
      break;
    }
    if (ProcessorsOf(cores, members) <= need) {
      for (const size_t member : members) {
        picked.insert(picked.end(), cores[member].processors.begin(),
                      cores[member].processors.end());
      }
      continue;
    }
    PickFrom(cores, members, need, start, picked);
  }
  std::sort(picked.begin(), picked.end());
  return picked;
}

uint64_t ProcessorStart(const std::array<uint8_t, 32>& seed) {
  uint64_t start = 0;
  for (size_t i = 0; i < 8; ++i) {
    start = (start << 8) | seed[i];
  }
  return start;
}

}  // namespace luzarix::core
