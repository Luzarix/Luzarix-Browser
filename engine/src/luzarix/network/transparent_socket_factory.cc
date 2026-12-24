// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/network/transparent_socket_factory.h"

#include <string>
#include <utility>

#include "luzarix/network/closed_network.h"
#include "luzarix/network/relay_datagram_client_socket.h"
#include "luzarix/network/transparent_tcp_socket.h"
#include "net/base/address_list.h"
#include "net/base/ip_address.h"
#include "net/log/net_log_source.h"
#include "net/log/net_log_source_type.h"
#include "net/socket/datagram_client_socket.h"
#include "net/socket/ssl_client_socket.h"
#include "net/socket/stream_socket.h"
#include "net/socket/transport_client_socket.h"

namespace luzarix::network {

namespace {

// Whether the socket is one of Chrome's DNS client, whose only name server is
// the gateway's DNS endpoint. The endpoint is on this computer: through the
// gateway the route's proxy would look for it on its own loopback address, and
// a proxy without UDP would refuse the query, so that every new name waited
// for the client's timeouts.
bool AsksGatewayDns(const net::NetLogSource& source) {
  std::string ip;
  uint16_t port = 0;
  return source.type == net::NetLogSourceType::DNS_TRANSACTION &&
         GatewayDnsEndpoint(&ip, &port);
}

}  // namespace

TransparentSocketFactory::TransparentSocketFactory(
    net::ClientSocketFactory* inner,
    std::unique_ptr<net::ClientSocketFactory> owned)
    : owned_(std::move(owned)), inner_(inner) {}

TransparentSocketFactory::~TransparentSocketFactory() {
  inner_ = nullptr;
}

std::unique_ptr<net::DatagramClientSocket>
TransparentSocketFactory::CreateDatagramClientSocket(
    net::DatagramSocket::BindType bind_type,
    net::handles::NetworkHandle target_network,
    net::NetLog* net_log,
    const net::NetLogSource& source) {
  if (AsksGatewayDns(source)) {
    return inner_->CreateDatagramClientSocket(bind_type, target_network,
                                              net_log, source);
  }
  return std::make_unique<RelayDatagramClientSocket>(net_log);
}

std::unique_ptr<net::TransportClientSocket>
TransparentSocketFactory::CreateTransportClientSocket(
    const net::AddressList& addresses,
    net::handles::NetworkHandle target_network,
    std::unique_ptr<net::SocketPerformanceWatcher> socket_performance_watcher,
    net::NetworkQualityEstimator* network_quality_estimator,
    net::NetLog* net_log,
    const net::NetLogSource& source) {
  std::string ip;
  uint16_t port = 0;
  net::IPAddress gateway;
  if (AsksGatewayDns(source) || addresses.empty() ||
      !GatewayEndpoint(&ip, &port) || !gateway.AssignFromIPLiteral(ip)) {
    // The DNS endpoint itself, or no gateway to go through: a socket that the
    // policy refuses to connect.
    return inner_->CreateTransportClientSocket(
        addresses, target_network, std::move(socket_performance_watcher),
        network_quality_estimator, net_log, source);
  }
  std::unique_ptr<net::TransportClientSocket> to_gateway =
      inner_->CreateTransportClientSocket(
          net::AddressList(net::IPEndPoint(gateway, port)), target_network,
          std::move(socket_performance_watcher), network_quality_estimator,
          net_log, source);
  return std::make_unique<TransparentTcpSocket>(std::move(to_gateway),
                                                addresses.front());
}

std::unique_ptr<net::SSLClientSocket>
TransparentSocketFactory::CreateSSLClientSocket(
    net::SSLClientContext* context,
    std::unique_ptr<net::StreamSocket> stream_socket,
    const net::HostPortPair& host_and_port,
    const net::SSLConfig& ssl_config) {
  return inner_->CreateSSLClientSocket(context, std::move(stream_socket),
                                       host_and_port, ssl_config);
}

std::unique_ptr<net::ClientSocketFactory> WrapSocketFactory(
    std::unique_ptr<net::ClientSocketFactory> inner) {
  if (!IsTransparent()) {
    return inner;
  }
  net::ClientSocketFactory* raw =
      inner ? inner.get() : net::ClientSocketFactory::GetDefaultFactory();
  return std::make_unique<TransparentSocketFactory>(raw, std::move(inner));
}

}  // namespace luzarix::network
