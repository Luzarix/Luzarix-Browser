// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/noise/seed.h"

#include <set>

#include "testing/gtest/include/gtest/gtest.h"

namespace luzarix::core {
namespace {

constexpr char kSeed[] = "qTc/2CLUqs3qopR5FmuuOkMvmOLdfwCPgWhmi3ihxy0=";

TEST(SeedTest, SipHashMatchesTheReferenceVector) {
  // Key 00..0f, message 00..0e: the test vector of the SipHash paper.
  const std::array<uint64_t, 2> key = {0x0706050403020100ull,
                                       0x0f0e0d0c0b0a0908ull};
  std::array<uint8_t, 15> message;
  for (size_t i = 0; i < message.size(); ++i) {
    message[i] = static_cast<uint8_t>(i);
  }
  EXPECT_EQ(SipHash24(key, message), 0xa129ca6149be45e5ull);
}

TEST(SeedTest, ParsesOnlyCanonicalBase64Of32Bytes) {
  EXPECT_TRUE(Seed::FromBase64(kSeed).has_value());
  EXPECT_FALSE(Seed::FromBase64("c2hvcnQ=").has_value());
  EXPECT_FALSE(Seed::FromBase64("qTc/2CLUqs3qopR5FmuuOkMvmOLdfwCPgWhmi3ihxy!=")
                   .has_value());
}

TEST(SeedTest, SameInputsGiveTheSameStream) {
  const Seed seed = *Seed::FromBase64(kSeed);
  NoiseStream first(seed, "canvas", "https://example.com");
  NoiseStream second(seed, "canvas", "https://example.com");
  for (int i = 0; i < 100; ++i) {
    ASSERT_EQ(first.Next(), second.Next());
  }
}

TEST(SeedTest, DomainsAndContextsAreIndependent) {
  const Seed seed = *Seed::FromBase64(kSeed);
  NoiseStream canvas(seed, "canvas", "https://example.com");
  NoiseStream audio(seed, "audio", "https://example.com");
  NoiseStream other(seed, "canvas", "https://example.org");
  const uint64_t value = canvas.Next();
  EXPECT_NE(value, audio.Next());
  EXPECT_NE(value, other.Next());
}

TEST(SeedTest, RangesAndUnitValuesStayInBounds) {
  NoiseStream stream(*Seed::FromBase64(kSeed), "test", "");
  std::set<int64_t> seen;
  for (int i = 0; i < 1000; ++i) {
    const int64_t value = stream.NextInRange(-2, 2);
    ASSERT_GE(value, -2);
    ASSERT_LE(value, 2);
    seen.insert(value);
    const double unit = stream.NextUnit();
    ASSERT_GE(unit, 0.0);
    ASSERT_LT(unit, 1.0);
  }
  EXPECT_EQ(seen.size(), 5u);
}

}  // namespace
}  // namespace luzarix::core
