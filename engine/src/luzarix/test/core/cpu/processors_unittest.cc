// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/cpu/processors.h"

#include <set>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

std::vector<HostCore> Cores(int count, int threads, int efficiency = 0,
                            int first = 0) {
  std::vector<HostCore> cores;
  for (int core = 0; core < count; ++core) {
    HostCore host{{}, efficiency};
    for (int thread = 0; thread < threads; ++thread) {
      host.processors.push_back(first + core * threads + thread);
    }
    cores.push_back(host);
  }
  return cores;
}

TEST(ProcessorsTest, ClaimingEveryProcessorKeepsThemAll) {
  EXPECT_TRUE(ChooseProcessors(Cores(6, 1), 6, 0).empty());
  EXPECT_TRUE(ChooseProcessors(Cores(6, 1), 0, 0).empty());
}

TEST(ProcessorsTest, ProfilesSpreadAndSpareTheFirstCore) {
  std::set<std::vector<int>> picks;
  for (uint64_t start = 0; start < 10; ++start) {
    const std::vector<int> picked = ChooseProcessors(Cores(6, 1), 4, start);
    ASSERT_EQ(picked.size(), 4u);
    EXPECT_EQ(picked.front() > 0, true) << "processor 0 left to the system";
    picks.insert(picked);
  }
  EXPECT_EQ(picks.size(), 5u);
}

TEST(ProcessorsTest, ThreadsComeAsWholeCores) {
  // 6 cores with two threads each: 4 threads are two whole cores.
  const std::vector<int> picked = ChooseProcessors(Cores(6, 2), 4, 3);
  ASSERT_EQ(picked.size(), 4u);
  EXPECT_EQ(picked[0] / 2, picked[1] / 2);
  EXPECT_EQ(picked[2] / 2, picked[3] / 2);
  EXPECT_NE(picked[0] / 2, 0);
}

TEST(ProcessorsTest, FastCoresFirstOnHybridCpus) {
  // 4 performance cores with two threads (0-7), 4 efficiency cores (8-11).
  std::vector<HostCore> cores = Cores(4, 2, 1);
  for (const HostCore& core : Cores(4, 1, 0, 8)) {
    cores.push_back(core);
  }
  EXPECT_EQ(ChooseProcessors(cores, 6, 0), (std::vector<int>{2, 3, 4, 5, 6, 7}));
  const std::vector<int> ten = ChooseProcessors(cores, 10, 1);
  ASSERT_EQ(ten.size(), 10u);
  EXPECT_EQ(ten[7], 7);
  EXPECT_GE(ten[8], 8);
}

TEST(ProcessorsTest, StartComesFromTheSeed) {
  std::array<uint8_t, 32> seed = {};
  seed[7] = 5;
  EXPECT_EQ(ProcessorStart(seed), 5u);
  seed[0] = 1;
  EXPECT_EQ(ProcessorStart(seed), (uint64_t{1} << 56) + 5u);
}

}  // namespace
}  // namespace luzarix::core
