// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_NETWORK_TRANSPARENT_SOCKET_FACTORY_H_
#define LUZARIX_NETWORK_TRANSPARENT_SOCKET_FACTORY_H_

#include <memory>

#include "base/memory/raw_ptr.h"
#include "net/socket/client_socket_factory.h"

namespace luzarix::network {

// The socket factory of the network process in the transparent mode (ADR
// 0006): transport sockets become SOCKS5 CONNECTs through the gateway and
// datagram sockets go through its UDP relay, while Chrome believes it is on a
// direct network. Only the DNS client's sockets go straight to their server,
// the gateway's DNS endpoint. TLS sockets are the inner factory's.
class TransparentSocketFactory : public net::ClientSocketFactory {
 public:
  // |inner| makes the real sockets (to the gateway) and TLS; |owned| keeps it
  // alive when it is not the default factory.
  TransparentSocketFactory(net::ClientSocketFactory* inner,
                           std::unique_ptr<net::ClientSocketFactory> owned);
  TransparentSocketFactory(const TransparentSocketFactory&) = delete;
  TransparentSocketFactory& operator=(const TransparentSocketFactory&) = delete;
  ~TransparentSocketFactory() override;

  // net::ClientSocketFactory:
  std::unique_ptr<net::DatagramClientSocket> CreateDatagramClientSocket(
      net::DatagramSocket::BindType bind_type,
      net::handles::NetworkHandle target_network,
      net::NetLog* net_log,
      const net::NetLogSource& source) override;
  std::unique_ptr<net::TransportClientSocket> CreateTransportClientSocket(
      const net::AddressList& addresses,
      net::handles::NetworkHandle target_network,
      std::unique_ptr<net::SocketPerformanceWatcher> socket_performance_watcher,
      net::NetworkQualityEstimator* network_quality_estimator,
      net::NetLog* net_log,
      const net::NetLogSource& source) override;
  std::unique_ptr<net::SSLClientSocket> CreateSSLClientSocket(
      net::SSLClientContext* context,
      std::unique_ptr<net::StreamSocket> stream_socket,
      const net::HostPortPair& host_and_port,
      const net::SSLConfig& ssl_config) override;

 private:
  std::unique_ptr<net::ClientSocketFactory> owned_;
  raw_ptr<net::ClientSocketFactory> inner_;
};

// In the transparent mode, the factory wrapping |inner| (or the default
// factory when |inner| is null); otherwise |inner| unchanged.
std::unique_ptr<net::ClientSocketFactory> WrapSocketFactory(
    std::unique_ptr<net::ClientSocketFactory> inner);

}  // namespace luzarix::network

#endif  // LUZARIX_NETWORK_TRANSPARENT_SOCKET_FACTORY_H_
