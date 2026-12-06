# 30-network

The closed network (`docs/network.md`): with a gateway, the network process talks to the gateway only. Two modes:
behind the gateway as a SOCKS5 proxy (`--proxy-server`), or transparent (ADR 0006: no proxy configuration, sockets
through the gateway, Chrome's own DNS client with the gateway's DNS endpoint — HTTP/3 as in a real Chrome).

Patch: `closed-network.patch`.

| Hook | Calls |
|---|---|
| `SOCKS5ClientSocket` greeting (write, read size, check) | `luzarix::network::Socks5Greeting()` & co.: login with the route token (RFC 1929), pipelined after the greeting |
| `TCPSocketWin::Connect()` | `AllowsRemote()`: only the gateway's endpoints (SOCKS5, DNS), else `ERR_ACCESS_DENIED` |
| `UDPSocketWin::Connect()`, `SendTo()` | `AllowsUdpDestination()`: only the gateway's address (its relays and DNS endpoint) |
| `SystemHostResolverCall()` | `ResolveThroughGateway()` (SOCKS5 RESOLVE): names are never resolved on this computer |
| `HostResolverManager` task choice | behind the proxy: no built-in DNS client and no DoH, every name to the system task (the gateway) |
| `DnsClientImpl::BuildEffectiveConfig()` | transparent: the gateway's DNS endpoint is the only name server |
| `NetworkContext` socket factory | transparent: `WrapSocketFactory()` — transport sockets SOCKS5 CONNECT through the gateway, datagram sockets (QUIC) through its UDP relay |
| `p2p/socket_udp.cc` `DefaultSocketFactory()` | WebRTC's sockets are `RelayUdpSocket`: SOCKS5 UDP ASSOCIATE with the gateway |
| `P2PSocketManager::GetDefaultLocalAddress()` | `ModelLanAddress()`: WebRTC's default local address from the device model, no UDP probe |
