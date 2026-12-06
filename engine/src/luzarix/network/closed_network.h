// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_NETWORK_CLOSED_NETWORK_H_
#define LUZARIX_NETWORK_CLOSED_NETWORK_H_

#include <cstddef>
#include <cstdint>
#include <optional>
#include <span>
#include <string>
#include <string_view>
#include <vector>

// The closed network of an engine host (plan §6.1-6.2, docs/network.md): when
// the host has a gateway, every socket of the network process goes to the
// gateway's address and nowhere else, the system resolver is never asked, and
// the SOCKS5 greeting logs in with the profile's route token. Without a
// gateway (a development run) nothing changes.
//
// //net calls this, so it depends on //base only. Until the control channel
// delivers the network of a context (`contexts.open` -> `network`), the
// gateway comes in LUZARIX_GATEWAY ("127.0.0.1:<port>") and the token in
// LUZARIX_GATEWAY_TOKEN, inherited by the network process.
namespace luzarix::network {

// Whether this process has a gateway.
bool HasGateway();

// Whether a socket may connect to |ip| (a literal, "127.0.0.1") and |port|:
// any address without a gateway, only the gateway's endpoints (SOCKS5, DNS)
// with one. Refusals are logged ("luzarix: refused").
bool AllowsRemote(std::string_view ip, uint16_t port);

// Whether a UDP socket may send to |ip|:|port| (connected or not): any
// address without a gateway, only the gateway's address (its relays and DNS
// endpoint) with one. Binding sends nothing and is always allowed. Refusals
// are logged.
bool AllowsUdpDestination(std::string_view ip, uint16_t port);

// The transparent mode (ADR 0006): no proxy configuration in the engine; the
// network process's sockets go through the gateway.
bool IsTransparent();

// The gateway's DNS endpoint (Chrome's name server in the transparent mode);
// false without one.
bool GatewayDnsEndpoint(std::string* ip, uint16_t* port);

// The local network address the device model claims (WebRTC's default local
// address, its host candidate): LUZARIX_LAN_ADDRESS until the control channel
// delivers the model, else 192.168.1.64. Empty without a gateway.
std::string ModelLanAddress();

// The gateway's IP literal and port; false without a gateway.
bool GatewayEndpoint(std::string* ip, uint16_t* port);

// Whether the system resolver may be asked for |host|: never with a gateway
// (names travel inside SOCKS5). Refusals are logged.
bool AllowsSystemResolver(std::string_view host);

// The address of |host| as the gateway's way out sees it (SOCKS5 RESOLVE,
// Tor's extension 0xF0), for paths that need addresses (QUIC, WebRTC): an IP
// literal, or nothing. Blocking: for the host resolver's worker threads only.
std::optional<std::string> ResolveThroughGateway(std::string_view host);

// The SOCKS5 greeting (RFC 1928): "no authentication" without a token; with
// one, username/password only, followed at once by the login (RFC 1929: the
// token as the user name, an empty password) so both travel in one write.
std::vector<uint8_t> Socks5Greeting();

// Bytes of the gateway's answer to Socks5Greeting(): 2, or 4 with the login.
size_t Socks5GreetingReplySize();

// Whether |reply| (Socks5GreetingReplySize() bytes) accepts the greeting and,
// with a token, the login.
bool Socks5GreetingAccepted(std::span<const uint8_t> reply);

}  // namespace luzarix::network

#endif  // LUZARIX_NETWORK_CLOSED_NETWORK_H_
