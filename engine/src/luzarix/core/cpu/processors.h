// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_CPU_PROCESSORS_H_
#define LUZARIX_CORE_CPU_PROCESSORS_H_

#include <array>
#include <cstdint>
#include <vector>

namespace luzarix::core {

// A physical core of the host: its logical processors and its efficiency
// class (higher: faster, as Windows reports it; one class on most CPUs).
struct HostCore {
  std::vector<int> processors;
  int efficiency = 0;
};

// The logical processors a renderer of a model claiming |wanted| logical
// cores runs on (row 3, WU-B2-19), so worker scaling agrees with
// navigator.hardwareConcurrency: whole physical cores, the fastest class
// first, as a CPU with that many threads has them. |cores| is the host's cores
// in the system's order. Within a class the pick starts at the core |start|
// selects, so profiles running side by side spread over the cores, and it
// skips the system's first core (where Windows does much of its own work)
// while the others are enough. Empty when |wanted| covers every processor.
std::vector<int> ChooseProcessors(const std::vector<HostCore>& cores,
                                  int wanted,
                                  uint64_t start);

// The start of a profile's pick, from its seed.
uint64_t ProcessorStart(const std::array<uint8_t, 32>& seed);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_CPU_PROCESSORS_H_
