// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/network/closed_network.h"

#include <array>
#include <memory>
#include <optional>
#include <string>

#include "base/environment.h"
#include "base/logging.h"
#include "base/no_destructor.h"
#include "base/strings/string_number_conversions.h"
#include "base/strings/stringprintf.h"
#include "luzarix/network/blocking_exchange.h"

namespace luzarix::network {

namespace {

constexpr char kGatewayVariable[] = "LUZARIX_GATEWAY";
constexpr char kTokenVariable[] = "LUZARIX_GATEWAY_TOKEN";
constexpr uint8_t kVersion = 0x05;
constexpr uint8_t kNoAuthentication = 0x00;
constexpr uint8_t kUserPassword = 0x02;
constexpr uint8_t kLoginVersion = 0x01;

// LUZARIX_GATEWAY_MODE=transparent (ADR 0006): no proxy configuration, the
// sockets go through the gateway; LUZARIX_GATEWAY_DNS: its DNS endpoint.
constexpr char kModeVariable[] = "LUZARIX_GATEWAY_MODE";
constexpr char kDnsVariable[] = "LUZARIX_GATEWAY_DNS";

struct Gateway {
  std::string ip;
  uint16_t port = 0;
  std::string token;
  bool transparent = false;
  uint16_t dns_port = 0;
};

std::optional<Gateway> ReadGateway() {
  std::unique_ptr<base::Environment> environment = base::Environment::Create();
  const std::optional<std::string> address =
      environment->GetVar(kGatewayVariable);
  if (!address) {
    return std::nullopt;
  }
  const size_t colon = address->rfind(':');
  unsigned port = 0;
  if (colon == std::string::npos ||
      !base::StringToUint(std::string_view(*address).substr(colon + 1),
                          &port) ||
      port == 0 || port > 0xffff) {
    LOG(ERROR) << "luzarix: " << kGatewayVariable << " is not <ip>:<port>";
    return std::nullopt;
  }
  Gateway gateway;
  gateway.ip = address->substr(0, colon);
  gateway.port = static_cast<uint16_t>(port);
  gateway.token = environment->GetVar(kTokenVariable).value_or("");
  gateway.transparent =
      environment->GetVar(kModeVariable).value_or("") == "transparent";
  const std::string dns = environment->GetVar(kDnsVariable).value_or("");
  const size_t dns_colon = dns.rfind(':');
  unsigned dns_port = 0;
  if (dns_colon != std::string::npos &&
      dns.substr(0, dns_colon) == gateway.ip &&
      base::StringToUint(std::string_view(dns).substr(dns_colon + 1),
                         &dns_port) &&
      dns_port > 0 && dns_port <= 0xffff) {
    gateway.dns_port = static_cast<uint16_t>(dns_port);
  }
  if (gateway.token.size() > 255) {
    gateway.token.clear();
  }
  return gateway;
}

const std::optional<Gateway>& TheGateway() {
  static const base::NoDestructor<std::optional<Gateway>> gateway(
      ReadGateway());
  return *gateway;
}

bool HasToken() {
  return TheGateway() && !TheGateway()->token.empty();
}

}  // namespace

bool HasGateway() {
  return TheGateway().has_value();
}

bool IsTransparent() {
  return HasGateway() && TheGateway()->transparent;
}

bool GatewayDnsEndpoint(std::string* ip, uint16_t* port) {
  if (!HasGateway() || TheGateway()->dns_port == 0) {
    return false;
  }
  *ip = TheGateway()->ip;
  *port = TheGateway()->dns_port;
  return true;
}

bool AllowsRemote(std::string_view ip, uint16_t port) {
  if (!HasGateway() || (ip == TheGateway()->ip &&
                        (port == TheGateway()->port ||
                         (port != 0 && port == TheGateway()->dns_port)))) {
    return true;
  }
  LOG(ERROR) << "luzarix: refused a connection to " << ip << ":" << port;
  return false;
}

bool AllowsUdpDestination(std::string_view ip, uint16_t port) {
  // The relays' and the DNS endpoint's ports are on the gateway's address.
  if (!HasGateway() || ip == TheGateway()->ip) {
    return true;
  }
  LOG(ERROR) << "luzarix: refused a UDP socket to " << ip << ":" << port;
  return false;
}

std::string ModelLanAddress() {
  if (!HasGateway()) {
    return std::string();
  }
  std::unique_ptr<base::Environment> environment = base::Environment::Create();
  return environment->GetVar("LUZARIX_LAN_ADDRESS").value_or("192.168.1.64");
}

bool GatewayEndpoint(std::string* ip, uint16_t* port) {
  if (!HasGateway()) {
    return false;
  }
  *ip = TheGateway()->ip;
  *port = TheGateway()->port;
  return true;
}

bool AllowsSystemResolver(std::string_view host) {
  if (!HasGateway()) {
    return true;
  }
  LOG(ERROR) << "luzarix: refused the system resolver for " << host;
  return false;
}

std::vector<uint8_t> Socks5Greeting() {
  if (!HasToken()) {
    return {kVersion, 0x01, kNoAuthentication};
  }
  const std::string& token = TheGateway()->token;
  std::vector<uint8_t> greeting = {kVersion, 0x01, kUserPassword, kLoginVersion,
                                   static_cast<uint8_t>(token.size())};
  greeting.insert(greeting.end(), token.begin(), token.end());
  greeting.push_back(0x00);  // An empty password.
  return greeting;
}

size_t Socks5GreetingReplySize() {
  return HasToken() ? 4 : 2;
}

bool Socks5GreetingAccepted(std::span<const uint8_t> reply) {
  if (reply.size() != Socks5GreetingReplySize() || reply[0] != kVersion) {
    return false;
  }
  if (!HasToken()) {
    return reply[1] == kNoAuthentication;
  }
  return reply[1] == kUserPassword && reply[2] == kLoginVersion &&
         reply[3] == 0x00;
}

namespace {

// An IP literal of the RESOLVE reply's address (4 or 16 bytes).
std::string AddressLiteral(std::span<const uint8_t> address) {
  if (address.size() == 4) {
    return base::StringPrintf("%u.%u.%u.%u", address[0], address[1], address[2],
                              address[3]);
  }
  std::string literal;
  for (size_t i = 0; i < address.size(); i += 2) {
    literal += base::StringPrintf("%s%x", i ? ":" : "",
                                  (address[i] << 8) | address[i + 1]);
  }
  return literal;
}

}  // namespace

std::optional<std::string> ResolveThroughGateway(std::string_view host) {
  if (!HasGateway() || host.empty() || host.size() > 255) {
    return std::nullopt;
  }
  std::unique_ptr<BlockingExchange> exchange =
      BlockingExchange::Connect(TheGateway()->ip, TheGateway()->port);
  if (!exchange) {
    return std::nullopt;
  }
  std::vector<uint8_t> message = Socks5Greeting();
  const std::array<uint8_t, 5> request = {kVersion, 0xF0, 0x00, 0x03,
                                          static_cast<uint8_t>(host.size())};
  message.insert(message.end(), request.begin(), request.end());
  message.insert(message.end(), host.begin(), host.end());
  message.insert(message.end(), {0x00, 0x00});
  if (!exchange->Send(message)) {
    return std::nullopt;
  }
  const std::optional<std::vector<uint8_t>> greeting =
      exchange->Receive(Socks5GreetingReplySize());
  const std::optional<std::vector<uint8_t>> head = exchange->Receive(4);
  if (!greeting || !Socks5GreetingAccepted(*greeting) || !head ||
      (*head)[1] != 0x00) {
    return std::nullopt;
  }
  const size_t size = (*head)[3] == 0x01 ? 4 : (*head)[3] == 0x04 ? 16 : 0;
  const std::optional<std::vector<uint8_t>> rest =
      size ? exchange->Receive(size + 2) : std::nullopt;
  if (!rest) {
    return std::nullopt;
  }
  LOG(WARNING) << "luzarix: resolved " << host << " through the gateway";
  return AddressLiteral(std::span<const uint8_t>(*rest).first(size));
}

}  // namespace luzarix::network
