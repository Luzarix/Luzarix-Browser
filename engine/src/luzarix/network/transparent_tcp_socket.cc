// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/network/transparent_tcp_socket.h"

#include <utility>

#include "base/functional/bind.h"
#include "luzarix/network/closed_network.h"
#include "luzarix/network/own_ports.h"
#include "net/base/host_port_pair.h"
#include "net/base/ip_address.h"
#include "net/base/ip_endpoint.h"
#include "net/base/net_errors.h"
#include "net/socket/socks5_client_socket.h"
#include "net/traffic_annotation/network_traffic_annotation.h"

namespace luzarix::network {

namespace {

constexpr net::NetworkTrafficAnnotationTag kAnnotation =
    net::DefineNetworkTrafficAnnotation("luzarix_transparent_tcp", R"(
      semantics {
        sender: "Luzarix transparent network"
        description: "A page's connection through the profile's gateway."
        trigger: "Any connection of the profile."
        data: "The SOCKS5 login and CONNECT request."
        destination: LOCAL
      }
      policy {
        cookies_allowed: NO
        setting: "None."
        policy_exception_justification: "The local gateway of the profile."
      })");

// What the gateway's |refusal| (docs/reference/network.md) is on a computer's
// own network. Chrome acts on these errors, and tells them to a site that asks
// for reports of failed connections.
int NetworkError(uint8_t refusal) {
  switch (refusal) {
    case 0x02:  // The route has no way out.
      return net::ERR_INTERNET_DISCONNECTED;
    case 0x03:  // The way out does not work.
      return net::ERR_ADDRESS_UNREACHABLE;
    case 0x04:  // The target was not reached.
    case 0x06:  // It did not answer in time.
      return net::ERR_CONNECTION_TIMED_OUT;
    case 0x05:
      return net::ERR_CONNECTION_REFUSED;
    default:
      return net::ERR_CONNECTION_FAILED;
  }
}

}  // namespace

TransparentTcpSocket::TransparentTcpSocket(
    std::unique_ptr<net::TransportClientSocket> to_gateway,
    const net::IPEndPoint& destination)
    : destination_(destination), to_gateway_(to_gateway.get()) {
  // The destination as a literal: the gateway connects to that address.
  tunnel_ = std::make_unique<net::SOCKS5ClientSocket>(
      std::move(to_gateway), net::HostPortPair::FromIPEndPoint(destination),
      kAnnotation);
}

TransparentTcpSocket::~TransparentTcpSocket() {
  to_gateway_ = nullptr;
}

int TransparentTcpSocket::Connect(net::CompletionOnceCallback callback) {
  if (!to_gateway_->IsConnected()) {
    BindToOwnPort(*to_gateway_);
  }
  const int result = to_gateway_->Connect(base::BindOnce(
      &TransparentTcpSocket::OnGatewayConnected, weak_factory_.GetWeakPtr()));
  if (result == net::ERR_IO_PENDING) {
    connect_callback_ = std::move(callback);
    return result;
  }
  if (result != net::OK) {
    return result;
  }
  const int tunnel = tunnel_->Connect(base::BindOnce(
      &TransparentTcpSocket::OnTunnelReady, weak_factory_.GetWeakPtr()));
  if (tunnel == net::ERR_IO_PENDING) {
    connect_callback_ = std::move(callback);
    return tunnel;
  }
  return Finished(tunnel);
}

void TransparentTcpSocket::OnGatewayConnected(int result) {
  if (result != net::OK) {
    std::move(connect_callback_).Run(result);
    return;
  }
  const int tunnel = tunnel_->Connect(base::BindOnce(
      &TransparentTcpSocket::OnTunnelReady, weak_factory_.GetWeakPtr()));
  if (tunnel != net::ERR_IO_PENDING) {
    OnTunnelReady(tunnel);
  }
}

void TransparentTcpSocket::OnTunnelReady(int result) {
  std::move(connect_callback_).Run(Finished(result));
}

int TransparentTcpSocket::Finished(int result) {
  connected_ = result == net::OK;
  return result == net::ERR_SOCKS_CONNECTION_FAILED
             ? NetworkError(tunnel_->refusal())
             : result;
}

void TransparentTcpSocket::Disconnect() {
  connected_ = false;
  tunnel_->Disconnect();
}

bool TransparentTcpSocket::IsConnected() const {
  return connected_ && tunnel_->IsConnected();
}

bool TransparentTcpSocket::IsConnectedAndIdle() const {
  return connected_ && tunnel_->IsConnectedAndIdle();
}

int TransparentTcpSocket::GetPeerAddress(net::IPEndPoint* address) const {
  if (!IsConnected()) {
    return net::ERR_SOCKET_NOT_CONNECTED;
  }
  *address = destination_;
  return net::OK;
}

int TransparentTcpSocket::GetLocalAddress(net::IPEndPoint* address) const {
  const int result = to_gateway_->GetLocalAddress(address);
  net::IPAddress model;
  if (result == net::OK && model.AssignFromIPLiteral(ModelLanAddress())) {
    // The connection to the gateway is bound to a loopback address; pages read
    // the own address of a TCP TURN connection in
    // RTCPeerConnectionIceErrorEvent.
    *address = net::IPEndPoint(model, PortForPages(address->port()));
  }
  return result;
}

const net::NetLogWithSource& TransparentTcpSocket::NetLog() const {
  return tunnel_->NetLog();
}

bool TransparentTcpSocket::WasEverUsed() const {
  return tunnel_->WasEverUsed();
}

net::NextProto TransparentTcpSocket::GetNegotiatedProtocol() const {
  return net::NextProto::kProtoUnknown;
}

bool TransparentTcpSocket::GetSSLInfo(net::SSLInfo* ssl_info) {
  return false;
}

int64_t TransparentTcpSocket::GetTotalReceivedBytes() const {
  return tunnel_->GetTotalReceivedBytes();
}

void TransparentTcpSocket::ApplySocketTag(const net::SocketTag& tag) {
  tunnel_->ApplySocketTag(tag);
}

int TransparentTcpSocket::Bind(const net::IPEndPoint& local_addr) {
  // Chrome binds no connection of a page; its end is the host's own port.
  return net::ERR_NOT_IMPLEMENTED;
}

bool TransparentTcpSocket::SetNoDelay(bool no_delay) {
  return to_gateway_->SetNoDelay(no_delay);
}

bool TransparentTcpSocket::SetKeepAlive(bool enable, int delay_secs) {
  return to_gateway_->SetKeepAlive(enable, delay_secs);
}

int TransparentTcpSocket::Read(net::IOBuffer* buf,
                               int buf_len,
                               net::CompletionOnceCallback callback) {
  return tunnel_->Read(buf, buf_len, std::move(callback));
}

int TransparentTcpSocket::ReadIfReady(net::IOBuffer* buf,
                                      int buf_len,
                                      net::CompletionOnceCallback callback) {
  return tunnel_->ReadIfReady(buf, buf_len, std::move(callback));
}

int TransparentTcpSocket::CancelReadIfReady() {
  return tunnel_->CancelReadIfReady();
}

int TransparentTcpSocket::Write(
    net::IOBuffer* buf,
    int buf_len,
    net::CompletionOnceCallback callback,
    const net::NetworkTrafficAnnotationTag& traffic_annotation) {
  return tunnel_->Write(buf, buf_len, std::move(callback), traffic_annotation);
}

int TransparentTcpSocket::SetReceiveBufferSize(int32_t size) {
  return to_gateway_->SetReceiveBufferSize(size);
}

int TransparentTcpSocket::SetSendBufferSize(int32_t size) {
  return to_gateway_->SetSendBufferSize(size);
}

}  // namespace luzarix::network
