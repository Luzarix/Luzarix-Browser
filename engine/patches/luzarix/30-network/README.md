# 30-network

The closed network (`docs/network.md`): with a gateway, the network process talks to the gateway only.

| Patch | Hook | Calls |
|---|---|---|
| `closed-network.patch` | `SOCKS5ClientSocket` greeting (write, read size, check) | `luzarix::network::Socks5Greeting()` & co.: login with the route token (RFC 1929), pipelined after the greeting |
| | `TCPSocketWin::Connect()` | `AllowsRemote()`: only the gateway's address, else `ERR_ACCESS_DENIED` |
| | `UDPSocketWin::Connect()`, `Bind()` | `AllowsUdp()`: no UDP until it goes through the gateway's relay |
| | `SystemHostResolverCall()` | `AllowsSystemResolver()`: never with a gateway (`ERR_NAME_NOT_RESOLVED`) |
