// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include <winsock2.h>
#include <ws2tcpip.h>

#include <string>

#include "luzarix/network/blocking_exchange.h"

namespace luzarix::network {

namespace {

constexpr DWORD kTimeoutMs = 5000;

class WinsockExchange : public BlockingExchange {
 public:
  explicit WinsockExchange(SOCKET socket) : socket_(socket) {}
  ~WinsockExchange() override { ::closesocket(socket_); }

  bool Send(std::span<const uint8_t> bytes) override {
    while (!bytes.empty()) {
      const int sent =
          ::send(socket_, reinterpret_cast<const char*>(bytes.data()),
                 static_cast<int>(bytes.size()), 0);
      if (sent <= 0) {
        return false;
      }
      bytes = bytes.subspan(static_cast<size_t>(sent));
    }
    return true;
  }

  std::optional<std::vector<uint8_t>> Receive(size_t count) override {
    std::vector<uint8_t> bytes(count);
    std::span<uint8_t> rest(bytes);
    while (!rest.empty()) {
      const int got = ::recv(socket_, reinterpret_cast<char*>(rest.data()),
                             static_cast<int>(rest.size()), 0);
      if (got <= 0) {
        return std::nullopt;
      }
      rest = rest.subspan(static_cast<size_t>(got));
    }
    return bytes;
  }

 private:
  const SOCKET socket_;
};

}  // namespace

// static
std::unique_ptr<BlockingExchange> BlockingExchange::Connect(std::string_view ip,
                                                            uint16_t port) {
  sockaddr_in address = {};
  address.sin_family = AF_INET;
  address.sin_port = ::htons(port);
  const std::string literal(ip);
  if (::inet_pton(AF_INET, literal.c_str(), &address.sin_addr) != 1) {
    return nullptr;
  }
  const SOCKET socket = ::socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
  if (socket == INVALID_SOCKET) {
    return nullptr;
  }
  ::setsockopt(socket, SOL_SOCKET, SO_RCVTIMEO,
               reinterpret_cast<const char*>(&kTimeoutMs), sizeof(kTimeoutMs));
  ::setsockopt(socket, SOL_SOCKET, SO_SNDTIMEO,
               reinterpret_cast<const char*>(&kTimeoutMs), sizeof(kTimeoutMs));
  if (::connect(socket, reinterpret_cast<const sockaddr*>(&address),
                sizeof(address)) != 0) {
    ::closesocket(socket);
    return nullptr;
  }
  return std::make_unique<WinsockExchange>(socket);
}

}  // namespace luzarix::network
