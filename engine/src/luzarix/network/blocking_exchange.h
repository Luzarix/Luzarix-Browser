// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_NETWORK_BLOCKING_EXCHANGE_H_
#define LUZARIX_NETWORK_BLOCKING_EXCHANGE_H_

#include <cstddef>
#include <cstdint>
#include <memory>
#include <optional>
#include <span>
#include <string_view>
#include <vector>

namespace luzarix::network {

// A short blocking TCP conversation with the gateway, for callers that already
// run on a blocking worker thread (the host resolver's): connect, send, read
// exact byte counts, each step within a few seconds. Platform code: win/.
class BlockingExchange {
 public:
  // Null when the gateway cannot be reached.
  static std::unique_ptr<BlockingExchange> Connect(std::string_view ip,
                                                   uint16_t port);
  virtual ~BlockingExchange() = default;

  virtual bool Send(std::span<const uint8_t> bytes) = 0;
  // Exactly |count| bytes, or nothing.
  virtual std::optional<std::vector<uint8_t>> Receive(size_t count) = 0;
};

}  // namespace luzarix::network

#endif  // LUZARIX_NETWORK_BLOCKING_EXCHANGE_H_
