// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

// The association of a relay socket: the local socket on 127.0.0.1 and the
// control connection that asks the gateway for its UDP relay.

#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/logging.h"
#include "luzarix/network/closed_network.h"
#include "luzarix/network/own_ports.h"
#include "luzarix/network/relay_udp_socket.h"
#include "net/base/address_list.h"
#include "net/base/io_buffer.h"
#include "net/base/ip_address.h"
#include "net/base/net_errors.h"
#include "net/base/network_handle.h"
#include "net/socket/tcp_client_socket.h"
#include "net/socket/udp_server_socket.h"
#include "net/traffic_annotation/network_traffic_annotation.h"

namespace luzarix::network {

namespace {

// A gateway answers RESOLVE and UDP ASSOCIATE with an IPv4 bound address.
constexpr size_t kAssociateReplySize = 10;
constexpr net::NetworkTrafficAnnotationTag kAnnotation =
    net::DefineNetworkTrafficAnnotation("luzarix_udp_relay", R"(
      semantics {
        sender: "Luzarix UDP relay"
        description: "Opens the UDP relay of the profile's local gateway."
        trigger: "A page's WebRTC."
        data: "The SOCKS5 login and UDP ASSOCIATE request."
        destination: LOCAL
      }
      policy {
        cookies_allowed: NO
        setting: "None."
        policy_exception_justification: "The local gateway of the profile."
      })");

}  // namespace

int RelayUdpSocket::Listen(const net::IPEndPoint& address) {
  std::string ip;
  uint16_t port = 0;
  if (!GatewayEndpoint(&ip, &port)) {
    return net::ERR_ACCESS_DENIED;
  }
  net::IPAddress gateway;
  if (!gateway.AssignFromIPLiteral(ip)) {
    return net::ERR_ACCESS_DENIED;
  }
  requested_ = address;
  udp_ = std::make_unique<net::UDPServerSocket>(net_log_.net_log(),
                                                net_log_.source());
  udp_->UseNonBlockingIO();
  const int bound =
      udp_->Listen(net::IPEndPoint(net::IPAddress::IPv4Localhost(), 0));
  if (bound != net::OK) {
    return bound;
  }
  net::IPEndPoint local;
  if (udp_->GetLocalAddress(&local) == net::OK &&
      model_address_.AssignFromIPLiteral(ModelLanAddress())) {
    KnowLocalPort(local.port());
  }
  auto control = std::make_unique<net::TCPClientSocket>(
      net::AddressList(net::IPEndPoint(gateway, port)), nullptr, nullptr,
      net_log_.net_log(), net_log_.source(),
      net::handles::kInvalidNetworkHandle);
  BindToOwnPort(*control);
  control_ = std::move(control);
  const int connected = control_->Connect(base::BindOnce(
      &RelayUdpSocket::OnControlConnected, weak_factory_.GetWeakPtr()));
  if (connected != net::ERR_IO_PENDING) {
    OnControlConnected(connected);
  }
  return net::OK;
}

void RelayUdpSocket::OnControlConnected(int result) {
  net::IPEndPoint local;
  if (result != net::OK || udp_->GetLocalAddress(&local) != net::OK) {
    LOG(ERROR) << "luzarix: no UDP relay: " << net::ErrorToString(result);
    return;
  }
  // UDP ASSOCIATE, declaring the local socket the datagrams come from.
  std::vector<uint8_t> message = Socks5Greeting();
  message.insert(message.end(), {0x05, 0x03, 0x00});
  AppendEndpoint(message, local);
  control_buffer_ = base::MakeRefCounted<net::VectorIOBuffer>(message);
  const int written =
      control_->Write(control_buffer_.get(), control_buffer_->size(),
                      base::BindOnce(&RelayUdpSocket::OnControlWritten,
                                     weak_factory_.GetWeakPtr()),
                      kAnnotation);
  if (written != net::ERR_IO_PENDING) {
    OnControlWritten(written);
  }
}

void RelayUdpSocket::OnControlWritten(int result) {
  if (result != control_buffer_->size()) {
    LOG(ERROR) << "luzarix: the UDP relay request was not sent";
    return;
  }
  ReadControl(Socks5GreetingReplySize() + kAssociateReplySize);
}

void RelayUdpSocket::ReadControl(size_t count) {
  control_wanted_ = count;
  control_buffer_ = base::MakeRefCounted<net::IOBufferWithSize>(
      static_cast<int>(count - control_reply_.size()));
  const int read =
      control_->Read(control_buffer_.get(), control_buffer_->size(),
                     base::BindOnce(&RelayUdpSocket::OnControlRead,
                                    weak_factory_.GetWeakPtr()));
  if (read != net::ERR_IO_PENDING) {
    OnControlRead(read);
  }
}

void RelayUdpSocket::End() {
  ended_ = true;
  relay_.reset();
  read_buffer_.reset();
  read_address_ = nullptr;
  if (read_callback_) {
    // The caller may destroy this socket in it.
    std::move(read_callback_).Run(net::ERR_SOCKET_NOT_CONNECTED);
  }
}

void RelayUdpSocket::OnControlRead(int result) {
  if (result <= 0) {
    // Before the reply: no UDP on this way out, silent as in a network that
    // blocks it. After it: the gateway ended the association.
    if (relay_) {
      End();
    }
    return;
  }
  if (relay_) {
    ReadControl(1);  // Only watches for the end.
    return;
  }
  const base::span<const uint8_t> got =
      control_buffer_->first(static_cast<size_t>(result));
  control_reply_.insert(control_reply_.end(), got.begin(), got.end());
  if (control_reply_.size() < control_wanted_) {
    ReadControl(control_wanted_);
    return;
  }
  const size_t greeting = Socks5GreetingReplySize();
  const base::span<const uint8_t> reply = base::span(control_reply_);
  if (!Socks5GreetingAccepted(reply.first(greeting)) ||
      reply[greeting + 1] != 0x00 || reply[greeting + 3] != 0x01) {
    LOG(ERROR) << "luzarix: the gateway refused the UDP relay";
    return;
  }
  const base::span<const uint8_t> bound = reply.subspan(greeting + 4);
  relay_ = net::IPEndPoint(net::IPAddress(bound.first(4u)),
                           static_cast<uint16_t>((bound[4] << 8) | bound[5]));
  control_reply_.clear();
  SendWaiting();
  ReadControl(1);  // Only watches for the end.
}

}  // namespace luzarix::network
