// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/network/relay_udp_socket.h"

#include <algorithm>
#include <utility>

#include "base/containers/flat_set.h"
#include "base/functional/bind.h"
#include "base/functional/callback_helpers.h"
#include "base/logging.h"
#include "base/no_destructor.h"
#include "net/base/io_buffer.h"
#include "net/base/ip_address.h"
#include "net/base/net_errors.h"
#include "net/socket/stream_socket.h"
#include "net/socket/udp_server_socket.h"

namespace luzarix::network {

namespace {

// Most bytes a SOCKS5 UDP header takes (an IPv6 destination).
constexpr size_t kMostHeader = 22;
constexpr size_t kMostWaiting = 64;

// The local ports of this process's sockets (one sequence: the network
// service's).
base::flat_set<uint16_t>& LocalPorts() {
  static base::NoDestructor<base::flat_set<uint16_t>> ports;
  return *ports;
}

}  // namespace

// static
void RelayUdpSocket::AppendEndpoint(std::vector<uint8_t>& out,
                                    const net::IPEndPoint& at) {
  out.push_back(at.address().IsIPv4() ? 0x01 : 0x04);
  for (uint8_t byte : at.address().bytes()) {
    out.push_back(byte);
  }
  out.push_back(static_cast<uint8_t>(at.port() >> 8));
  out.push_back(static_cast<uint8_t>(at.port() & 0xff));
}

RelayUdpSocket::RelayUdpSocket(net::NetLog* net_log)
    : net_log_(net::NetLogWithSource::Make(net_log,
                                           net::NetLogSourceType::UDP_SOCKET)) {
}

RelayUdpSocket::~RelayUdpSocket() {
  Close();
}

void RelayUdpSocket::SendWaiting() {
  while (!waiting_.empty()) {
    SendNow(waiting_.front(), *relay_);
    waiting_.pop_front();
  }
}

int RelayUdpSocket::SendNow(const std::vector<uint8_t>& datagram,
                            const net::IPEndPoint& to) {
  auto buffer = base::MakeRefCounted<net::VectorIOBuffer>(datagram);
  const int sent =
      udp_->SendTo(buffer.get(), buffer->size(), to, base::DoNothing());
  return sent == net::ERR_IO_PENDING ? net::OK : sent;
}

void RelayUdpSocket::KnowLocalPort(uint16_t port) {
  local_port_ = port;
  LocalPorts().insert(port);
}

std::optional<net::IPEndPoint> RelayUdpSocket::Neighbour(
    const net::IPEndPoint& address) const {
  if (address.address() != model_address_ ||
      !LocalPorts().contains(address.port())) {
    return std::nullopt;
  }
  return net::IPEndPoint(net::IPAddress::IPv4Localhost(), address.port());
}

bool RelayUdpSocket::FromNeighbour() const {
  return wrapped_from_.address() == net::IPAddress::IPv4Localhost() &&
         LocalPorts().contains(wrapped_from_.port());
}

int RelayUdpSocket::SendTo(net::IOBuffer* buf,
                           int buf_len,
                           const net::IPEndPoint& address,
                           net::CompletionOnceCallback callback) {
  if (!udp_ || ended_) {
    return net::ERR_SOCKET_NOT_CONNECTED;
  }
  const base::span<const uint8_t> payload =
      buf->first(static_cast<size_t>(buf_len));
  if (const std::optional<net::IPEndPoint> neighbour = Neighbour(address)) {
    const int sent = SendNow({payload.begin(), payload.end()}, *neighbour);
    return sent < 0 ? sent : buf_len;
  }
  std::vector<uint8_t> datagram = {0x00, 0x00, 0x00};
  AppendEndpoint(datagram, address);
  datagram.insert(datagram.end(), payload.begin(), payload.end());
  if (!relay_) {
    if (waiting_.size() < kMostWaiting) {
      waiting_.push_back(std::move(datagram));
    }
    return buf_len;
  }
  const int sent = SendNow(datagram, *relay_);
  return sent < 0 ? sent : buf_len;
}

int RelayUdpSocket::RecvFrom(net::IOBuffer* buf,
                             int buf_len,
                             net::IPEndPoint* address,
                             net::CompletionOnceCallback callback) {
  if (!udp_ || ended_) {
    return net::ERR_SOCKET_NOT_CONNECTED;
  }
  read_buffer_ = buf;
  read_length_ = buf_len;
  read_address_ = address;
  const int result = ReadWrapped();
  if (result == net::ERR_IO_PENDING) {
    read_callback_ = std::move(callback);
  }
  return result;
}

int RelayUdpSocket::ReadWrapped() {
  while (true) {
    wrapped_buffer_ = base::MakeRefCounted<net::IOBufferWithSize>(
        read_length_ + static_cast<int>(kMostHeader));
    const int got = udp_->RecvFrom(wrapped_buffer_.get(),
                                   wrapped_buffer_->size(), &wrapped_from_,
                                   base::BindOnce(&RelayUdpSocket::OnReceived,
                                                  weak_factory_.GetWeakPtr()));
    if (got == net::ERR_IO_PENDING) {
      return got;
    }
    const int payload = Unwrap(got);
    if (payload != net::ERR_INVALID_RESPONSE) {
      return payload;
    }
  }
}

void RelayUdpSocket::OnReceived(int result) {
  if (ended_) {
    return;
  }
  int payload = Unwrap(result);
  if (payload == net::ERR_INVALID_RESPONSE) {
    payload = ReadWrapped();
  }
  if (payload != net::ERR_IO_PENDING && read_callback_) {
    std::move(read_callback_).Run(payload);
  }
}

int RelayUdpSocket::Unwrap(int result) {
  if (result < 0) {
    return result;
  }
  if (FromNeighbour()) {
    return Deliver(wrapped_buffer_->first(static_cast<size_t>(result)),
                   net::IPEndPoint(model_address_, wrapped_from_.port()));
  }
  // Else only the relay's datagrams count; each carries the SOCKS5 UDP header.
  if (!relay_ || wrapped_from_ != *relay_ || result < 10) {
    return net::ERR_INVALID_RESPONSE;
  }
  const base::span<const uint8_t> got =
      wrapped_buffer_->first(static_cast<size_t>(result));
  const size_t size = got[3] == 0x01 ? 4 : got[3] == 0x04 ? 16 : 0;
  if (got[2] != 0x00 || size == 0 || got.size() < 4 + size + 2) {
    return net::ERR_INVALID_RESPONSE;
  }
  const base::span<const uint8_t> port = got.subspan(4 + size, size_t{2});
  return Deliver(
      got.subspan(4 + size + 2),
      net::IPEndPoint(net::IPAddress(got.subspan(size_t{4}, size)),
                      static_cast<uint16_t>((port[0] << 8) | port[1])));
}

int RelayUdpSocket::Deliver(base::span<const uint8_t> payload,
                            const net::IPEndPoint& from) {
  *read_address_ = from;
  const size_t copied =
      std::min(payload.size(), static_cast<size_t>(read_length_));
  read_buffer_->first(copied).copy_from(payload.first(copied));
  return static_cast<int>(copied);
}

void RelayUdpSocket::Close() {
  if (local_port_ != 0) {
    LocalPorts().erase(local_port_);
    local_port_ = 0;
  }
  weak_factory_.InvalidateWeakPtrs();
  control_.reset();
  udp_.reset();
  relay_.reset();
}

int RelayUdpSocket::GetLocalAddress(net::IPEndPoint* address) const {
  net::IPEndPoint local;
  if (!udp_ || udp_->GetLocalAddress(&local) != net::OK) {
    return net::ERR_SOCKET_NOT_CONNECTED;
  }
  // The interface WebRTC asked for, with the local socket's port.
  *address = net::IPEndPoint(requested_.address(), local.port());
  return net::OK;
}

}  // namespace luzarix::network
