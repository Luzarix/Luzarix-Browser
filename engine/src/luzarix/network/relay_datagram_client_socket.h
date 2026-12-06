// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_NETWORK_RELAY_DATAGRAM_CLIENT_SOCKET_H_
#define LUZARIX_NETWORK_RELAY_DATAGRAM_CLIENT_SOCKET_H_

#include <cstdint>

#include "luzarix/network/relay_udp_socket.h"
#include "net/base/ip_endpoint.h"
#include "net/socket/datagram_client_socket.h"

namespace luzarix::network {

// A connected UDP socket (QUIC) through the gateway's UDP relay (ADR 0006): a
// RelayUdpSocket whose datagrams all go to one peer. Chrome sees a socket
// connected to the peer; the peer sees the route's way out.
class RelayDatagramClientSocket : public net::DatagramClientSocket {
 public:
  explicit RelayDatagramClientSocket(net::NetLog* net_log);
  RelayDatagramClientSocket(const RelayDatagramClientSocket&) = delete;
  RelayDatagramClientSocket& operator=(const RelayDatagramClientSocket&) =
      delete;
  ~RelayDatagramClientSocket() override;

  // net::DatagramClientSocket:
  int Connect(const net::IPEndPoint& address) override;
  int ConnectUsingNetwork(net::handles::NetworkHandle network,
                          const net::IPEndPoint& address) override;
  int ConnectUsingDefaultNetwork(const net::IPEndPoint& address) override;
  int ConnectAsync(const net::IPEndPoint& address,
                   net::CompletionOnceCallback callback) override;
  int ConnectUsingNetworkAsync(net::handles::NetworkHandle network,
                               const net::IPEndPoint& address,
                               net::CompletionOnceCallback callback) override;
  int ConnectUsingDefaultNetworkAsync(
      const net::IPEndPoint& address,
      net::CompletionOnceCallback callback) override;
  net::handles::NetworkHandle GetBoundNetwork() const override;
  base::expected<net::DatagramsMetadata, net::Error> ReadMultiple(
      net::IOBuffer* buf,
      size_t buf_len,
      size_t max_message_size,
      base::OnceCallback<void(base::expected<net::DatagramsMetadata,
                                             net::Error>)> callback) override;
  void ApplySocketTag(const net::SocketTag& tag) override {}
  int SetMulticastInterface(uint32_t interface_index) override;

  // net::Socket:
  int Read(net::IOBuffer* buf,
           int buf_len,
           net::CompletionOnceCallback callback) override;
  int Write(
      net::IOBuffer* buf,
      int buf_len,
      net::CompletionOnceCallback callback,
      const net::NetworkTrafficAnnotationTag& traffic_annotation) override;
  int SetReceiveBufferSize(int32_t size) override;
  int SetSendBufferSize(int32_t size) override;

  // net::DatagramSocket:
  void Close() override;
  int GetPeerAddress(net::IPEndPoint* address) const override;
  int GetLocalAddress(net::IPEndPoint* address) const override;
  void UseNonBlockingIO() override {}
  int SetDoNotFragment() override;
  int SetRecvTos() override;
  int SetTos(net::DiffServCodePoint dscp, net::EcnCodePoint ecn) override;
  void SetMsgConfirm(bool confirm) override {}
  const net::NetLogWithSource& NetLog() const override;
  net::DscpAndEcn GetLastTos() const override;

 private:
  RelayUdpSocket relay_;
  net::IPEndPoint peer_;
  // Where a received datagram came from (only the peer answers).
  net::IPEndPoint from_;
};

}  // namespace luzarix::network

#endif  // LUZARIX_NETWORK_RELAY_DATAGRAM_CLIENT_SOCKET_H_
