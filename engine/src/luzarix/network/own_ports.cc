// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/network/own_ports.h"

#include <array>
#include <numeric>
#include <string>

#include "base/rand_util.h"
#include "luzarix/network/closed_network.h"
#include "net/base/ip_address.h"
#include "net/base/ip_endpoint.h"
#include "net/base/net_errors.h"
#include "net/socket/transport_client_socket.h"

namespace luzarix::network {

namespace {

// Windows gives connections the ports from 49152 to 65535. Ours are as many
// right below.
constexpr uint16_t kCount = 16384;
constexpr uint16_t kFirstOfWindows = 49152;
constexpr uint16_t kFirst = kFirstOfWindows - kCount;

// A computer may keep blocks of ports for itself (virtual machines do).
constexpr int kTries = 8;

class OwnPorts {
 public:
  OwnPorts()
      : address_(127,
                 static_cast<uint8_t>(base::RandIntInclusive(1, 254)),
                 static_cast<uint8_t>(base::RandIntInclusive(0, 255)),
                 static_cast<uint8_t>(base::RandIntInclusive(1, 254))) {
    std::iota(ports_.begin(), ports_.end(), kFirst);
    base::RandomShuffle(ports_.begin(), ports_.end());
  }

  net::IPEndPoint Next() {
    const uint16_t port = ports_[next_];
    next_ = (next_ + 1) % kCount;
    return net::IPEndPoint(address_, port);
  }

 private:
  const net::IPAddress address_;
  std::array<uint16_t, kCount> ports_;
  size_t next_ = 0;
};

// Whether the gateway is on this computer, as the service's always is.
bool IsGatewayHere() {
  std::string ip;
  uint16_t port = 0;
  net::IPAddress gateway;
  return GatewayEndpoint(&ip, &port) && gateway.AssignFromIPLiteral(ip) &&
         gateway.IsIPv4() && gateway.IsLoopback();
}

}  // namespace

void BindToOwnPort(net::TransportClientSocket& socket) {
  if (!IsGatewayHere()) {
    return;
  }
  static OwnPorts ports;
  for (int i = 0; i < kTries; ++i) {
    if (socket.Bind(ports.Next()) == net::OK) {
      return;
    }
  }
}

uint16_t PortForPages(uint16_t port) {
  return port >= kFirst && port < kFirstOfWindows ? port + kCount : port;
}

}  // namespace luzarix::network
