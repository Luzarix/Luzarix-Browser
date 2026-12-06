// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

// Options of a relay socket: buffer sizes reach the local socket; marking,
// fragmentation and multicast have no meaning through a relay.

#include "luzarix/network/relay_udp_socket.h"

#include "net/base/net_errors.h"
#include "net/socket/udp_server_socket.h"

namespace luzarix::network {

int RelayUdpSocket::SetReceiveBufferSize(int32_t size) {
  return udp_ ? udp_->SetReceiveBufferSize(size) : net::OK;
}

int RelayUdpSocket::SetSendBufferSize(int32_t size) {
  return udp_ ? udp_->SetSendBufferSize(size) : net::OK;
}

int RelayUdpSocket::SetDoNotFragment() {
  return net::OK;
}

int RelayUdpSocket::SetRecvTos() {
  return net::OK;
}

int RelayUdpSocket::SetTos(net::DiffServCodePoint dscp, net::EcnCodePoint ecn) {
  return net::OK;
}

int RelayUdpSocket::JoinGroup(const net::IPAddress& group_address) const {
  return net::ERR_NOT_IMPLEMENTED;
}

int RelayUdpSocket::LeaveGroup(const net::IPAddress& group_address) const {
  return net::ERR_NOT_IMPLEMENTED;
}

int RelayUdpSocket::SetMulticastInterface(uint32_t interface_index) {
  return net::ERR_NOT_IMPLEMENTED;
}

int RelayUdpSocket::SetMulticastTimeToLive(int time_to_live) {
  return net::ERR_NOT_IMPLEMENTED;
}

int RelayUdpSocket::SetMulticastLoopbackMode(bool loopback) {
  return net::ERR_NOT_IMPLEMENTED;
}

int RelayUdpSocket::SetDiffServCodePoint(net::DiffServCodePoint dscp) {
  return net::OK;
}

int RelayUdpSocket::GetPeerAddress(net::IPEndPoint* address) const {
  return net::ERR_SOCKET_NOT_CONNECTED;
}

const net::NetLogWithSource& RelayUdpSocket::NetLog() const {
  return net_log_;
}

net::DscpAndEcn RelayUdpSocket::GetLastTos() const {
  return {net::DSCP_DEFAULT, net::ECN_DEFAULT};
}

}  // namespace luzarix::network
