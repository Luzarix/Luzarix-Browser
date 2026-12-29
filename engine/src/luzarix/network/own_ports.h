// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_NETWORK_OWN_PORTS_H_
#define LUZARIX_NETWORK_OWN_PORTS_H_

#include <cstdint>

namespace net {
class TransportClientSocket;
}

// The engine's end of its connections to the gateway
// (docs/reference/network.md).
//
// A connection that leaves the choice to Windows takes a port of one range all
// programs of the computer share. With many profiles it runs short, and long
// before Windows refuses some of the random ports Chrome asks for
// (WSAENOBUFS): each refusal was a request, a worker or a page that failed. So
// a host has a loopback address of its own and takes ports below that range.
// It takes all of them in a random order before any comes again: one just
// closed cannot connect to the gateway for some minutes.
//
// For the network service's thread only.
namespace luzarix::network {

// Binds |socket|, a new one that goes to the gateway, to the host's next port.
// When none can be had the choice is left to Windows.
void BindToOwnPort(net::TransportClientSocket& socket);

// What a page is told for |port| of a connection to the gateway: a port of
// Windows' range, as on any computer.
uint16_t PortForPages(uint16_t port);

}  // namespace luzarix::network

#endif  // LUZARIX_NETWORK_OWN_PORTS_H_
