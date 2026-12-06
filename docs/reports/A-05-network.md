# A-05 — Closed network

| | |
|---|---|
| Question | Can the engine's network process be closed so that every socket goes to the gateway only, no name is resolved on the computer, the SOCKS5 login carries the profile's route token, and UDP (QUIC, WebRTC) leaves only through the gateway's relay with the way out's address? |
| Method | Local engine build (Chromium 158.0.8127.107), offscreen. A standalone gateway (`lb-gateway` example `gateway_direct`, one direct route) and the engine with the gateway and token (`LUZARIX_GATEWAY`, `LUZARIX_GATEWAY_TOKEN` until `lbc/1`) and `--proxy-server=socks5://<gateway>`. A page loads two other sites and gathers WebRTC candidates against a STUN server named by host name. During the run the socket table of every engine process is sampled (`Get-NetTCPConnection`, `Get-NetUDPEndpoint`); afterwards the engine log is searched for refusals and gateway resolutions (`engine/build/closed_network_check.py`). |
| Date | 2026-12-06 |
| Verdict | **go** for the closed network and WebRTC through the relay; QUIC first fell back (ADR 0005), then **go** with the transparent mode (ADR [0006](../adr/0006-transparent-network-mode.md), section below). |

## What the engine does with a gateway (`30-network/closed-network.patch`, `//luzarix/network`)

| Point | Behaviour |
|---|---|
| `TCPSocketWin::Connect` | only the gateway's address; anything else `ERR_ACCESS_DENIED`, logged |
| SOCKS5 greeting | username/password only, the route token as user name and an empty password (RFC 1929), pipelined after the greeting |
| `SystemHostResolverCall` | never asks the computer: SOCKS5 `RESOLVE` (Tor's `0xF0`) to the gateway, whose route answers with the address its way out sees |
| `HostResolverManager` | no built-in DNS client, no DoH: every name goes to the system task, i.e. the gateway |
| `UDPSocketWin::Bind` / `Connect` | binds only on 127.0.0.1 (a relay's local socket); connected UDP refused |
| WebRTC sockets (`p2p/socket_udp.cc`) | `RelayUdpSocket`: local socket on 127.0.0.1, control connection with SOCKS5 `UDP ASSOCIATE`, datagrams in the SOCKS5 UDP header |
| WebRTC default local address (`P2PSocketManager`) | answered from the device model (`ModelLanAddress()`), no UDP probe of the routing table |

Gateway side: `lb-socks` `Command::Resolve`, `Upstream::resolve` (direct routes resolve with their resolver; proxy
routes answer "command not supported" until names are resolved through the proxy), handler in `lb-gateway`
`session.rs`; tests `lb-test-proxies/tests/gateway_resolve.rs`.

## Results (two runs after the last change)

| Done-when | Result |
|---|---|
| Socket audit shows only the gateway | TCP: the gateway's address only (plus sockets in state Bound while a connect starts); UDP: two sockets, both on 127.0.0.1 (the relays) |
| System resolver call counter = 0 | 0 refusals logged and no `getaddrinfo`: the only resolution, `stun.l.google.com`, went through the gateway |
| WebRTC candidates carry only the way out's address | one `srflx` candidate, the route's exit address; no host candidate with this computer's address. The STUN server's name was resolved by the gateway |
| QUIC through a UDP-capable upstream | **not reached — fallback**: Chrome uses no QUIC through a SOCKS5 proxy (below) |
| Login | a SOCKS5 greeting without the token gets `05 ff`; the engine's sessions log in (gateway: 8 sessions, 0 refused) |

Other sites (example.com, example.org) loaded through the gateway in every run.

## Findings

1. **QUIC.** Chrome's QUIC session pool works only on direct connections (or QUIC proxies); with a SOCKS5 proxy
   every request is TCP. HTTP/3 through the gateway therefore needs a *transparent* mode: no proxy configuration,
   every TCP and UDP socket of the network process redirected to the gateway (CONNECT / UDP ASSOCIATE with the
   destination address), names resolved by `RESOLVE`. Until then QUIC stays off through the gateway — what a real
   Chrome behind a SOCKS5 proxy does (ADR 0005).
2. **ungoogled-chromium changes two WebRTC defaults** that real Chrome does not: `webrtc.ip_handling_policy` is
   `disable_non_proxied_udp` (no candidates at all without a proxy), and host candidates are not hidden behind mDNS
   names (the computer's local address appears in plain text when the policy allows host candidates). Both are
   visible to sites: the engine must set the policy per profile mode (`auto`, `proxy_udp`, `tcp_only`, `disabled`,
   `direct`) and restore mDNS obfuscation (B3-09). The check sets `default` in the profile's preferences.
3. **Chromium's own DNS** (the built-in client sends UDP to the DNS server; DoH goes out as HTTPS) is off with a
   gateway; WebRTC needs addresses, so names travel to the gateway by `RESOLVE` rather than inside SOCKS5 requests.
4. **Proxy routes** answer `RESOLVE` with "not supported" for now: B3-08 resolves names through the proxy (DoH
   through the route's tunnel, or the proxy's own `RESOLVE` where it has one), so the resolver's place matches the
   exit.
5. **Host candidates**: the relay socket reports the address WebRTC asked for; with the model's LAN address and mDNS
   restored, a host candidate like a real device's (`<uuid>.local`) appears — part of B3-09.

## Files

- Engine: `engine/src/luzarix/network/` (`closed_network`, `blocking_exchange` + `win/`, `relay_udp_*`), patch
  `30-network/closed-network.patch` (11 upstream files with build files).
- Service: `lb-socks` (`Command::Resolve`), `lb-upstream` (`Upstream::resolve`, `UpstreamError::ResolveUnsupported`),
  `lb-gateway` (`RESOLVE` handler; example `gateway_direct`).
- Checks: `engine/build/closed_network_check.py`; `lb-test-proxies/tests/gateway_resolve.rs`.

## HTTP/3 like a real Chrome: the transparent mode (WU-A-05b, 2026-12-07)

The owner requires HTTP/3 as a real Chrome uses it. ADR 0006 replaces the proxy configuration with a transparent
mode (`LUZARIX_GATEWAY_MODE=transparent`, `--no-proxy-server`):

| Piece | Where |
|---|---|
| Transport sockets: SOCKS5 CONNECT through the gateway to the destination's address; Chrome sees a direct connection | `luzarix::network::TransparentTcpSocket` (on Chrome's `SOCKS5ClientSocket` with the token login) |
| Datagram sockets (QUIC): through the UDP relay, connected to one peer | `RelayDatagramClientSocket` (on `RelayUdpSocket`) |
| The network process's socket factory wraps the real one | `TransparentSocketFactory`, hook in `NetworkContext` |
| Chrome's DNS client keeps running; its only name server is the gateway's DNS endpoint | hook in `DnsClientImpl::BuildEffectiveConfig()` |
| The gateway's DNS endpoint: UDP + TCP on `127.0.0.1`, queries forwarded unchanged over DNS over HTTPS through the route (A, AAAA, HTTPS records) | `lb-gateway` `dns.rs`, `Gateway::dns_endpoint()` |
| Policy: TCP to the gateway's endpoints, UDP only to the gateway's address (relays, DNS) | `AllowsRemote()`, `AllowsUdpDestination()` |

Result (`engine/build/http3_check.py`: two HTTP/3 origins fetched 4 times each, `nextHopProtocol`):

| Run | Protocols | Sockets of the engine | System resolver |
|---|---|---|---|
| reference: this computer's network, no gateway | **h3** ×8 | — | — |
| transparent, through the gateway | **h3** ×8, from the first request | TCP only to the gateway; UDP only on 127.0.0.1 (relays) | 0 calls, 0 refusals |

`closed_network_check.py --mode transparent`: other sites load, one `srflx` WebRTC candidate (the way out's
address), sockets only to the gateway and loopback; the proxy mode keeps passing as before.

Left for B3-08: a pooled DoH connection (each query opens TLS now), the resolver per route (the exit's region),
IPv6 reachability from the model (Chrome's probe is refused, so AAAA is not asked), and `RESOLVE` through proxies.
