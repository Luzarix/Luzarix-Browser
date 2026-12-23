"""The anchored edits of `30-network/network-service.patch`: the network service's side of the closed network — its
socket factory in the transparent mode, WebRTC's sockets through the gateway's UDP relay, and what a page's WebRTC may
learn about the local network (the device model's address, one interface, `.local` names without multicast DNS)."""

PATCH = "luzarix/30-network/network-service.patch"

EDITS = {
    "services/network/BUILD.gn": [
        ('    "//mojo/public/cpp/system",\n    "//net",\n    "//net:extras",\n',
         '    "//mojo/public/cpp/system",\n    "//luzarix/network:local_names",\n    "//luzarix/network:relay_udp",\n'
         '    "//luzarix/network:transparent",\n    "//net",\n    "//net:extras",\n'),
    ],
    "services/network/DEPS": [
        ("include_rules = [\n",
         'include_rules = [\n  "+luzarix/network/closed_network.h",\n  "+luzarix/network/local_names.h",\n'
         '  "+luzarix/network/relay_udp_socket.h",\n  "+luzarix/network/transparent_socket_factory.h",\n'),
    ],
    "services/network/network_context.cc": [
        ('#include "services/network/network_context.h"\n',
         '#include "services/network/network_context.h"\n\n#include "luzarix/network/local_names.h"\n'
         '#include "luzarix/network/transparent_socket_factory.h"\n'),
        ("  mdns_responder_manager_->CreateMdnsResponder(std::move(responder_receiver));\n#else\n  NOTREACHED();\n",
         "  mdns_responder_manager_->CreateMdnsResponder(std::move(responder_receiver));\n#else\n"
         "  // Luzarix: Chrome's names of local addresses without multicast DNS.\n"
         "  luzarix::network::CreateLocalNameResponder(std::move(responder_receiver));\n"),
        ("#if BUILDFLAG(IS_WIN)\n  if (params_->socket_brokers) {\n    builder.set_client_socket_factory(\n"
         "        std::make_unique<BrokeredClientSocketFactory>(\n"
         "            std::move(params_->socket_brokers->client)));\n  }\n#endif\n",
         "  std::unique_ptr<net::ClientSocketFactory> socket_factory;\n"
         "#if BUILDFLAG(IS_WIN)\n  if (params_->socket_brokers) {\n"
         "    socket_factory = std::make_unique<BrokeredClientSocketFactory>(\n"
         "        std::move(params_->socket_brokers->client));\n  }\n#endif\n"
         "  // Luzarix: in the transparent mode sockets go through the gateway while\n"
         "  // Chrome believes it is on a direct network (ADR 0006).\n"
         "  socket_factory =\n      luzarix::network::WrapSocketFactory(std::move(socket_factory));\n"
         "  if (socket_factory) {\n    builder.set_client_socket_factory(std::move(socket_factory));\n  }\n"),
    ],
    "services/network/p2p/socket_manager.cc": [
        ('#include "services/network/p2p/socket_manager.h"\n',
         '#include "services/network/p2p/socket_manager.h"\n\n#include "luzarix/network/closed_network.h"\n'
         '#include "luzarix/network/local_names.h"\n'),
        ("    net::HostPortPair host(host_name_, 0);\n",
         "    // Luzarix: `.local` names are this process's own; none is asked for on the\n"
         "    // network or from a name server.\n"
         "    if (enable_mdns_ && HasLocalTld(host_name_)) {\n"
         "      net::IPAddressList own;\n"
         "      const std::optional<net::IPAddress> address =\n"
         "          luzarix::network::AddressOfLocalName(host_name_);\n"
         "      if (address && family.value_or(net::GetAddressFamily(*address)) ==\n"
         "                         net::GetAddressFamily(*address)) {\n"
         "        own.push_back(*address);\n      }\n"
         "      std::move(done_callback_).Run(own);\n      return;\n    }\n\n"
         "    net::HostPortPair host(host_name_, 0);\n"),
        ("    LOG(ERROR) << \"GetNetworkList failed.\";\n  }\n",
         "    LOG(ERROR) << \"GetNetworkList failed.\";\n  }\n"
         "  // Luzarix: with a gateway WebRTC knows the device model's interface only.\n"
         "  if (luzarix::network::HasGateway()) {\n    return luzarix::network::ModelNetworkList(list);\n  }\n"),
        ("  DCHECK(family == AF_INET || family == AF_INET6);\n",
         "  DCHECK(family == AF_INET || family == AF_INET6);\n"
         "  // Luzarix: with a gateway no UDP socket probes the routing table; the device\n"
         "  // model's local address answers (IPv4 only).\n"
         "  if (luzarix::network::HasGateway()) {\n    net::IPAddress model;\n"
         "    if (family != AF_INET ||\n"
         "        !model.AssignFromIPLiteral(luzarix::network::ModelLanAddress())) {\n"
         "      model = net::IPAddress();\n    }\n    std::move(callback).Run(model);\n    return;\n  }\n"),
    ],
    "services/network/p2p/socket_udp.cc": [
        ('#include "services/network/p2p/socket_udp.h"\n',
         '#include "services/network/p2p/socket_udp.h"\n\n#include "luzarix/network/closed_network.h"\n'
         '#include "luzarix/network/relay_udp_socket.h"\n'),
        ("std::unique_ptr<net::DatagramServerSocket> DefaultSocketFactory(\n    net::NetLog* net_log) {\n",
         "std::unique_ptr<net::DatagramServerSocket> DefaultSocketFactory(\n    net::NetLog* net_log) {\n"
         "  // Luzarix: with a gateway, WebRTC's datagrams go through its UDP relay.\n"
         "  if (luzarix::network::HasGateway()) {\n"
         "    return std::make_unique<luzarix::network::RelayUdpSocket>(net_log);\n  }\n"),
    ],
}
