// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_NETWORK_LOCAL_NAMES_H_
#define LUZARIX_NETWORK_LOCAL_NAMES_H_

#include <optional>
#include <string_view>

#include "mojo/public/cpp/bindings/pending_receiver.h"
#include "net/base/ip_address.h"
#include "net/base/network_interfaces.h"
#include "services/network/public/mojom/mdns_responder.mojom-forward.h"

// What a page's WebRTC may learn about the local network (docs/reference/network.md
// "QUIC and WebRTC"): Chrome hides a local address behind a random
// "<uuid>.local" name and announces the name over multicast DNS. Here the same
// names live in the network process only: nothing is sent to the local
// network, and the interfaces of this computer are never listed. All calls
// come from the network service's sequence.
namespace luzarix::network {

// Serves one renderer's name requests, as Chrome's MdnsResponder does: one name
// per address, counted references, everything gone when the pipe closes.
void CreateLocalNameResponder(
    mojo::PendingReceiver<::network::mojom::MdnsResponder> receiver);

// The address behind |host| (with or without the final dot) when a responder of
// this process made the name; nothing for any other name.
std::optional<net::IPAddress> AddressOfLocalName(std::string_view host);

// The interfaces WebRTC may use with a gateway: one, with the device model's
// local address and the name and type of the first network in |real|.
net::NetworkInterfaceList ModelNetworkList(
    const net::NetworkInterfaceList& real);

}  // namespace luzarix::network

#endif  // LUZARIX_NETWORK_LOCAL_NAMES_H_
