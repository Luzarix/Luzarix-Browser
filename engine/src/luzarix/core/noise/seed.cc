// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/noise/seed.h"

#include <string>
#include <vector>

#include "luzarix/core/noise/siphash_rounds.h"

namespace luzarix::core {

namespace {

int Base64Value(char c) {
  if (c >= 'A' && c <= 'Z')
    return c - 'A';
  if (c >= 'a' && c <= 'z')
    return c - 'a' + 26;
  if (c >= '0' && c <= '9')
    return c - '0' + 52;
  if (c == '+')
    return 62;
  if (c == '/')
    return 63;
  return -1;
}

// The little-endian word of the first 8 bytes of |bytes|.
uint64_t ReadWord(std::span<const uint8_t> bytes) {
  uint64_t word = 0;
  for (int i = 7; i >= 0; --i) {
    word = (word << 8) | bytes[i];
  }
  return word;
}

void AppendWord(std::vector<uint8_t>& out, uint64_t word) {
  for (int i = 0; i < 8; ++i) {
    out.push_back(static_cast<uint8_t>(word >> (8 * i)));
  }
}

}  // namespace

Seed::Seed(const std::array<uint8_t, kSize>& bytes) : bytes_(bytes) {}

std::optional<Seed> Seed::FromBase64(std::string_view text) {
  if (text.size() != 44 || text[43] != '=' || text[42] == '=') {
    return std::nullopt;
  }
  std::array<uint8_t, kSize> bytes{};
  uint32_t buffer = 0;
  int bits = 0;
  size_t out = 0;
  for (char c : text.substr(0, 43)) {
    const int value = Base64Value(c);
    if (value < 0) {
      return std::nullopt;
    }
    buffer = (buffer << 6) | static_cast<uint32_t>(value);
    bits += 6;
    if (bits >= 8 && out < kSize) {
      bits -= 8;
      bytes[out++] = static_cast<uint8_t>(buffer >> bits);
    }
  }
  if (out != kSize || (buffer & ((1u << bits) - 1)) != 0) {
    return std::nullopt;
  }
  return Seed(bytes);
}

uint64_t SipHash24(const std::array<uint64_t, 2>& key,
                   std::span<const uint8_t> data) {
  const size_t size = data.size();
  SipState state(key);
  const size_t full = size - size % 8;
  for (size_t i = 0; i < full; i += 8) {
    state.Absorb(ReadWord(data.subspan(i, 8)));
  }
  uint64_t last = static_cast<uint64_t>(size & 0xff) << 56;
  for (size_t i = full; i < size; ++i) {
    last |= static_cast<uint64_t>(data[i]) << (8 * (i - full));
  }
  state.Absorb(last);
  return state.Finish();
}

NoiseStream::NoiseStream(const Seed& seed,
                         std::string_view domain,
                         std::string_view context) {
  const std::span<const uint8_t> bytes(seed.bytes());
  key_ = {ReadWord(bytes.subspan(0, 8)) ^ ReadWord(bytes.subspan(16, 8)),
          ReadWord(bytes.subspan(8, 8)) ^ ReadWord(bytes.subspan(24, 8))};
  std::vector<uint8_t> message(domain.begin(), domain.end());
  message.push_back(0);
  message.insert(message.end(), context.begin(), context.end());
  prefix_ = SipHash24(key_, message);
}

uint64_t NoiseStream::Next() {
  std::vector<uint8_t> message;
  AppendWord(message, prefix_);
  AppendWord(message, counter_++);
  return SipHash24(key_, message);
}

double NoiseStream::NextUnit() {
  return static_cast<double>(Next() >> 11) * 0x1.0p-53;
}

int64_t NoiseStream::NextInRange(int64_t low, int64_t high) {
  const uint64_t span = static_cast<uint64_t>(high - low) + 1;
  if (span == 0) {
    return static_cast<int64_t>(Next());
  }
  const uint64_t limit = UINT64_MAX - UINT64_MAX % span;
  uint64_t value = Next();
  while (value >= limit) {
    value = Next();
  }
  return low + static_cast<int64_t>(value % span);
}

}  // namespace luzarix::core
