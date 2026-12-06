// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_NETWORK_RELAY_UDP_SOCKET_H_
#define LUZARIX_NETWORK_RELAY_UDP_SOCKET_H_

#include <cstdint>
#include <deque>
#include <memory>
#include <optional>
#include <vector>

#include "base/memory/raw_ptr.h"
#include "base/memory/scoped_refptr.h"
#include "base/memory/weak_ptr.h"
#include "net/base/completion_once_callback.h"
#include "net/base/ip_endpoint.h"
#include "net/log/net_log_with_source.h"
#include "net/socket/datagram_server_socket.h"

namespace net {
class IOBuffer;
class NetLog;
class StreamSocket;
class UDPServerSocket;
}  // namespace net

namespace luzarix::network {

// A UDP socket of WebRTC (P2P) whose datagrams go through the gateway's UDP
// relay (docs/network.md "UDP relay"): a local socket bound to 127.0.0.1, a
// TCP control connection to the gateway with SOCKS5 UDP ASSOCIATE, and every
// datagram wrapped in the SOCKS5 UDP header. Peers see the way out's address,
// never this computer's. Datagrams sent before the association is ready wait.
class RelayUdpSocket : public net::DatagramServerSocket {
 public:
  explicit RelayUdpSocket(net::NetLog* net_log);
  RelayUdpSocket(const RelayUdpSocket&) = delete;
  RelayUdpSocket& operator=(const RelayUdpSocket&) = delete;
  ~RelayUdpSocket() override;

  // net::DatagramServerSocket:
  int Listen(const net::IPEndPoint& address) override;
  int RecvFrom(net::IOBuffer* buf,
               int buf_len,
               net::IPEndPoint* address,
               net::CompletionOnceCallback callback) override;
  int SendTo(net::IOBuffer* buf,
             int buf_len,
             const net::IPEndPoint& address,
             net::CompletionOnceCallback callback) override;
  int SetReceiveBufferSize(int32_t size) override;
  int SetSendBufferSize(int32_t size) override;
  int SetDoNotFragment() override;
  int SetRecvTos() override;
  int SetTos(net::DiffServCodePoint dscp, net::EcnCodePoint ecn) override;
  void SetMsgConfirm(bool confirm) override {}
  void AllowAddressReuse() override {}
  void AllowBroadcast() override {}
  void AllowAddressSharingForMulticast() override {}
  int JoinGroup(const net::IPAddress& group_address) const override;
  int LeaveGroup(const net::IPAddress& group_address) const override;
  int SetMulticastInterface(uint32_t interface_index) override;
  int SetMulticastTimeToLive(int time_to_live) override;
  int SetMulticastLoopbackMode(bool loopback) override;
  int SetDiffServCodePoint(net::DiffServCodePoint dscp) override;
  void DetachFromThread() override {}
  void Close() override;
  int GetPeerAddress(net::IPEndPoint* address) const override;
  int GetLocalAddress(net::IPEndPoint* address) const override;
  void UseNonBlockingIO() override {}
  const net::NetLogWithSource& NetLog() const override;
  net::DscpAndEcn GetLastTos() const override;

 private:
  void OnControlConnected(int result);
  void OnControlWritten(int result);
  void ReadControl(size_t count);
  void OnControlRead(int result);
  void SendWaiting();
  // Appends the SOCKS5 address of |at| (type, address, port) to |out|.
  static void AppendEndpoint(std::vector<uint8_t>& out,
                             const net::IPEndPoint& at);
  int SendWrapped(const std::vector<uint8_t>& datagram);
  // Reads datagrams until one comes from the relay: its payload size, or
  // ERR_IO_PENDING.
  int ReadWrapped();
  void OnReceived(int result);
  // The payload of the received datagram into the caller's buffer; an
  // invalid one is ERR_INVALID_RESPONSE.
  int Unwrap(int result);

  net::NetLogWithSource net_log_;
  std::unique_ptr<net::UDPServerSocket> udp_;
  std::unique_ptr<net::StreamSocket> control_;
  // What Listen() was asked for: the address WebRTC reports as the host's.
  net::IPEndPoint requested_;
  std::optional<net::IPEndPoint> relay_;
  scoped_refptr<net::IOBuffer> control_buffer_;
  std::vector<uint8_t> control_reply_;
  size_t control_wanted_ = 0;
  std::deque<std::vector<uint8_t>> waiting_;
  // The caller's pending RecvFrom().
  scoped_refptr<net::IOBuffer> read_buffer_;
  int read_length_ = 0;
  raw_ptr<net::IPEndPoint> read_address_ = nullptr;
  net::CompletionOnceCallback read_callback_;
  scoped_refptr<net::IOBuffer> wrapped_buffer_;
  net::IPEndPoint wrapped_from_;
  base::WeakPtrFactory<RelayUdpSocket> weak_factory_{this};
};

}  // namespace luzarix::network

#endif  // LUZARIX_NETWORK_RELAY_UDP_SOCKET_H_
