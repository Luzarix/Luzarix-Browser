// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_SEED_SEED_H_
#define LUZARIX_CORE_SEED_SEED_H_

#include <array>
#include <cstdint>
#include <optional>
#include <span>
#include <string_view>

namespace luzarix::core {

// The profile seed (32 bytes, base64 in lbp/1 `noise.seed`): the profile's
// salt, the root of every choice the engine draws for the profile (where its
// renderers run, how the on-device model's download stalls). Never sent to a
// renderer.
class Seed {
 public:
  static constexpr size_t kSize = 32;

  explicit Seed(const std::array<uint8_t, kSize>& bytes);

  // Parses standard base64 with padding (44 characters).
  static std::optional<Seed> FromBase64(std::string_view text);

  const std::array<uint8_t, kSize>& bytes() const { return bytes_; }

 private:
  std::array<uint8_t, kSize> bytes_;
};

// A deterministic stream of pseudo-random numbers for one purpose: SipHash-2-4
// keyed by the seed over (domain, context, counter). The same seed, domain and
// context always give the same numbers, on every computer; outputs do not
// reveal the seed.
class SeedStream {
 public:
  // |domain| names the purpose ("on-device-model"); |context| the input.
  SeedStream(const Seed& seed,
             std::string_view domain,
             std::string_view context);

  uint64_t Next();
  // A number in [0, 1).
  double NextUnit();
  // A number in [low, high]; |low| <= |high|.
  int64_t NextInRange(int64_t low, int64_t high);

 private:
  std::array<uint64_t, 2> key_;
  uint64_t prefix_;
  uint64_t counter_ = 0;
};

// SipHash-2-4 of |data| with a 128-bit key (two little-endian words).
uint64_t SipHash24(const std::array<uint64_t, 2>& key,
                   std::span<const uint8_t> data);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_SEED_SEED_H_
