// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/network/relay_datagram_client_socket.h"

#include <utility>

#include "net/base/ip_address.h"
#include "net/base/net_errors.h"
#include "net/base/network_handle.h"

namespace luzarix::network {

RelayDatagramClientSocket::RelayDatagramClientSocket(net::NetLog* net_log)
    : relay_(net_log) {}

RelayDatagramClientSocket::~RelayDatagramClientSocket() = default;

int RelayDatagramClientSocket::Connect(const net::IPEndPoint& address) {
  peer_ = address;
  // The association opens in the background; datagrams sent before it is
  // ready wait in the relay socket.
  const net::IPAddress any = address.address().IsIPv4()
                                 ? net::IPAddress::IPv4AllZeros()
                                 : net::IPAddress::IPv6AllZeros();
  return relay_.Listen(net::IPEndPoint(any, 0));
}

int RelayDatagramClientSocket::ConnectUsingNetwork(
    net::handles::NetworkHandle network,
    const net::IPEndPoint& address) {
  return Connect(address);
}

int RelayDatagramClientSocket::ConnectUsingDefaultNetwork(
    const net::IPEndPoint& address) {
  return Connect(address);
}

int RelayDatagramClientSocket::ConnectAsync(
    const net::IPEndPoint& address,
    net::CompletionOnceCallback callback) {
  return Connect(address);
}

int RelayDatagramClientSocket::ConnectUsingNetworkAsync(
    net::handles::NetworkHandle network,
    const net::IPEndPoint& address,
    net::CompletionOnceCallback callback) {
  return Connect(address);
}

int RelayDatagramClientSocket::ConnectUsingDefaultNetworkAsync(
    const net::IPEndPoint& address,
    net::CompletionOnceCallback callback) {
  return Connect(address);
}

net::handles::NetworkHandle RelayDatagramClientSocket::GetBoundNetwork() const {
  return net::handles::kInvalidNetworkHandle;
}

base::expected<net::DatagramsMetadata, net::Error>
RelayDatagramClientSocket::ReadMultiple(
    net::IOBuffer* buf,
    size_t buf_len,
    size_t max_message_size,
    base::OnceCallback<void(base::expected<net::DatagramsMetadata, net::Error>)>
        callback) {
  return base::unexpected(net::ERR_NOT_IMPLEMENTED);
}

int RelayDatagramClientSocket::SetMulticastInterface(uint32_t interface_index) {
  return net::ERR_NOT_IMPLEMENTED;
}

int RelayDatagramClientSocket::Read(net::IOBuffer* buf,
                                    int buf_len,
                                    net::CompletionOnceCallback callback) {
  return relay_.RecvFrom(buf, buf_len, &from_, std::move(callback));
}

int RelayDatagramClientSocket::Write(
    net::IOBuffer* buf,
    int buf_len,
    net::CompletionOnceCallback callback,
    const net::NetworkTrafficAnnotationTag& traffic_annotation) {
  return relay_.SendTo(buf, buf_len, peer_, std::move(callback));
}

int RelayDatagramClientSocket::SetReceiveBufferSize(int32_t size) {
  return relay_.SetReceiveBufferSize(size);
}

int RelayDatagramClientSocket::SetSendBufferSize(int32_t size) {
  return relay_.SetSendBufferSize(size);
}

void RelayDatagramClientSocket::Close() {
  relay_.Close();
}

int RelayDatagramClientSocket::GetPeerAddress(net::IPEndPoint* address) const {
  *address = peer_;
  return net::OK;
}

int RelayDatagramClientSocket::GetLocalAddress(net::IPEndPoint* address) const {
  return relay_.GetLocalAddress(address);
}

int RelayDatagramClientSocket::SetDoNotFragment() {
  return relay_.SetDoNotFragment();
}

int RelayDatagramClientSocket::SetRecvTos() {
  return relay_.SetRecvTos();
}

int RelayDatagramClientSocket::SetTos(net::DiffServCodePoint dscp,
                                      net::EcnCodePoint ecn) {
  return relay_.SetTos(dscp, ecn);
}

const net::NetLogWithSource& RelayDatagramClientSocket::NetLog() const {
  return relay_.NetLog();
}

net::DscpAndEcn RelayDatagramClientSocket::GetLastTos() const {
  return relay_.GetLastTos();
}

}  // namespace luzarix::network
