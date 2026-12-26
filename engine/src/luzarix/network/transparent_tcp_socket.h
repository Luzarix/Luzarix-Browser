// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_NETWORK_TRANSPARENT_TCP_SOCKET_H_
#define LUZARIX_NETWORK_TRANSPARENT_TCP_SOCKET_H_

#include <cstdint>
#include <memory>

#include "base/memory/raw_ptr.h"
#include "base/memory/weak_ptr.h"
#include "net/base/completion_once_callback.h"
#include "net/base/ip_endpoint.h"
#include "net/socket/transport_client_socket.h"

namespace net {
class SOCKS5ClientSocket;
}

namespace luzarix::network {

// A TCP connection to |destination| as Chrome sees it, made through the
// gateway (ADR 0006): a TCP socket to the gateway, then SOCKS5 CONNECT to the
// destination's address with the route token. Chrome believes it connects
// directly, so it chooses its protocols as on a direct network; its own address
// is the device model's, as for datagrams (RelayUdpSocket), and a connection
// that fails has the errors of a direct one.
class TransparentTcpSocket : public net::TransportClientSocket {
 public:
  // |to_gateway| is an unconnected socket to the gateway's SOCKS5 endpoint.
  TransparentTcpSocket(std::unique_ptr<net::TransportClientSocket> to_gateway,
                       const net::IPEndPoint& destination);
  TransparentTcpSocket(const TransparentTcpSocket&) = delete;
  TransparentTcpSocket& operator=(const TransparentTcpSocket&) = delete;
  ~TransparentTcpSocket() override;

  // net::TransportClientSocket:
  int Bind(const net::IPEndPoint& local_addr) override;
  bool SetNoDelay(bool no_delay) override;
  bool SetKeepAlive(bool enable, int delay_secs) override;

  // net::StreamSocket:
  int Connect(net::CompletionOnceCallback callback) override;
  void Disconnect() override;
  bool IsConnected() const override;
  bool IsConnectedAndIdle() const override;
  int GetPeerAddress(net::IPEndPoint* address) const override;
  int GetLocalAddress(net::IPEndPoint* address) const override;
  const net::NetLogWithSource& NetLog() const override;
  bool WasEverUsed() const override;
  net::NextProto GetNegotiatedProtocol() const override;
  bool GetSSLInfo(net::SSLInfo* ssl_info) override;
  int64_t GetTotalReceivedBytes() const override;
  void ApplySocketTag(const net::SocketTag& tag) override;

  // net::Socket:
  int Read(net::IOBuffer* buf,
           int buf_len,
           net::CompletionOnceCallback callback) override;
  int ReadIfReady(net::IOBuffer* buf,
                  int buf_len,
                  net::CompletionOnceCallback callback) override;
  int CancelReadIfReady() override;
  int Write(
      net::IOBuffer* buf,
      int buf_len,
      net::CompletionOnceCallback callback,
      const net::NetworkTrafficAnnotationTag& traffic_annotation) override;
  int SetReceiveBufferSize(int32_t size) override;
  int SetSendBufferSize(int32_t size) override;

 private:
  void OnGatewayConnected(int result);
  void OnTunnelReady(int result);
  // The end of Connect() for Chrome: |result| of the tunnel as an error of the
  // network.
  int Finished(int result);

  const net::IPEndPoint destination_;
  // The gateway connection, owned by |tunnel_|.
  raw_ptr<net::TransportClientSocket> to_gateway_;
  std::unique_ptr<net::SOCKS5ClientSocket> tunnel_;
  net::CompletionOnceCallback connect_callback_;
  bool connected_ = false;
  base::WeakPtrFactory<TransparentTcpSocket> weak_factory_{this};
};

}  // namespace luzarix::network

#endif  // LUZARIX_NETWORK_TRANSPARENT_TCP_SOCKET_H_
