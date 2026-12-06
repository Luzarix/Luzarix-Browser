// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_NETWORK_CLOSED_NETWORK_H_
#define LUZARIX_NETWORK_CLOSED_NETWORK_H_

#include <cstddef>
#include <cstdint>
#include <span>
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
// any address without a gateway, only the gateway with one. Refusals are
// logged ("luzarix: refused").
bool AllowsRemote(std::string_view ip, uint16_t port);

// Whether UDP sockets may be opened at all: not with a gateway until UDP
// goes through the gateway's relay. Refusals are logged.
bool AllowsUdp();

// Whether the system resolver may be asked for |host|: never with a gateway
// (names travel inside SOCKS5). Refusals are logged.
bool AllowsSystemResolver(std::string_view host);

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
