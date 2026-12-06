// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/network/closed_network.h"

#include <memory>
#include <optional>
#include <string>

#include "base/environment.h"
#include "base/logging.h"
#include "base/no_destructor.h"
#include "base/strings/string_number_conversions.h"

namespace luzarix::network {

namespace {

constexpr char kGatewayVariable[] = "LUZARIX_GATEWAY";
constexpr char kTokenVariable[] = "LUZARIX_GATEWAY_TOKEN";
constexpr uint8_t kVersion = 0x05;
constexpr uint8_t kNoAuthentication = 0x00;
constexpr uint8_t kUserPassword = 0x02;
constexpr uint8_t kLoginVersion = 0x01;

struct Gateway {
  std::string ip;
  uint16_t port = 0;
  std::string token;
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

bool AllowsRemote(std::string_view ip, uint16_t port) {
  if (!HasGateway() || (ip == TheGateway()->ip && port == TheGateway()->port)) {
    return true;
  }
  LOG(ERROR) << "luzarix: refused a connection to " << ip << ":" << port;
  return false;
}

bool AllowsUdp() {
  if (!HasGateway()) {
    return true;
  }
  LOG(ERROR) << "luzarix: refused a UDP socket";
  return false;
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

}  // namespace luzarix::network
