# 30-network

The closed network (`docs/network.md`): with a gateway, the network process talks to the gateway only.

| Patch | Hook | Calls |
|---|---|---|
| `closed-network.patch` | `SOCKS5ClientSocket` greeting (write, read size, check) | `luzarix::network::Socks5Greeting()` & co.: login with the route token (RFC 1929), pipelined after the greeting |
| | `TCPSocketWin::Connect()` | `AllowsRemote()`: only the gateway's address, else `ERR_ACCESS_DENIED` |
| | `UDPSocketWin::Connect()` | `AllowsUdp()`: no connected UDP (QUIC: Chrome uses none through a SOCKS5 proxy) |
| | `UDPSocketWin::Bind()` | `AllowsUdpBind()`: only the loopback socket of a relay |
| | `p2p/socket_udp.cc` `DefaultSocketFactory()` | WebRTC's sockets are `luzarix::network::RelayUdpSocket`: SOCKS5 UDP ASSOCIATE with the gateway, datagrams with the SOCKS5 UDP header |
| | `SystemHostResolverCall()` | with a gateway `ResolveThroughGateway()` (SOCKS5 RESOLVE): names are never resolved on this computer |
| | `P2PSocketManager::GetDefaultLocalAddress()` | `ModelLanAddress()`: WebRTC's default local address from the device model, no UDP probe of the routing table |
| | `HostResolverManager` task choice | with a gateway no built-in DNS client and no DoH: every name goes to the system task (the gateway) |
