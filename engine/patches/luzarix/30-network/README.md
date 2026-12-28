# 30-network

The closed network (`docs/reference/network.md`): with a gateway, the network process talks to the gateway only. Two modes:
behind the gateway as a SOCKS5 proxy (`--proxy-server`), or transparent (ADR 0006: no proxy configuration, sockets
through the gateway, Chrome's own DNS client with the gateway's DNS endpoint — HTTP/3 as in a real Chrome).

Patches: `closed-network.patch` (`//net`), `network-service.patch` (`//services/network`; spec `network_service.py`),
`system-proxy.patch` (`//chrome/browser/net`; spec `system_proxy.py`, check `engine/build/background_check.py`),
`webrtc-local-names.patch` (content and Blink; spec `webrtc_local_names.py`), `request-rules.patch` (Chrome's header
service; spec `request_rules.py`, check `engine/build/rules_check.py`), `worker-requests.patch` (Blink; spec
`worker_requests.py`, check `engine/build/worker_requests_check.py`), `push-messages.patch` (GCM client; spec
`push_messages.py`, check `engine/build/background_check.py`), `masked-names.patch` (`//net`; spec `masked_names.py`, check
`engine/build/words_check.py`), `tunnel-errors.patch` (`//net`; spec `tunnel_errors.py`, check
`engine/build/network_errors_check.py`), `key-pins.patch` (`//net`; spec `key_pins.py`, check
`engine/tests/drift/sites.js` in `engine/build/drift_check.py`).

| Hook | Calls |
|---|---|
| `SOCKS5ClientSocket` greeting (write, read size, check) | `luzarix::network::Socks5Greeting()` & co.: login with the route token (RFC 1929), pipelined after the greeting |
| `SOCKS5ClientSocket` handshake reply | `refusal()`: why the gateway did not connect; `TransparentTcpSocket` makes the error of a direct connection of it |
| `TCPSocketWin::Connect()` | `AllowsRemote()`: only the gateway's endpoints (SOCKS5, DNS), else `ERR_ACCESS_DENIED` |
| `UDPSocketWin::Connect()`, `SendTo()` | `AllowsUdpDestination()`: only the gateway's address (its relays and DNS endpoint), and only from a socket bound to it: the system itself keeps such a socket on this computer |
| `SystemHostResolverCall()` | `ResolveThroughGateway()` (SOCKS5 RESOLVE): names are never resolved on this computer |
| `HostResolverManager` task choice | behind the proxy: no built-in DNS client and no DoH, every name to the system task (the gateway) |
| `DnsClientImpl::BuildEffectiveConfig()` | transparent: the gateway's DNS endpoint is the only name server |
| `NetworkContext` socket factory | transparent: `WrapSocketFactory()` — transport sockets SOCKS5 CONNECT through the gateway, datagram sockets (QUIC) through its UDP relay; the DNS client's sockets go straight to the gateway's DNS endpoint |
| `ProxyServiceFactory::CreateProxyConfigService()` | `luzarix::hooks::ProxySettingsBehindGateway()`: with a gateway no proxy of this computer is read or searched for |
| `p2p/socket_udp.cc` `DefaultSocketFactory()` | WebRTC's sockets are `RelayUdpSocket`: SOCKS5 UDP ASSOCIATE with the gateway |
| `P2PSocketManager::GetDefaultLocalAddress()` | `ModelLanAddress()`: WebRTC's default local address from the device model, no UDP probe |
| `P2PSocketManager::DoGetNetworkList()` | `ModelNetworkList()`: one interface with the model's address; this computer's interfaces are never listed |
| `NetworkContext::CreateMdnsResponder()` | `CreateLocalNameResponder()`: Chrome's `<uuid>.local` names without multicast DNS (ungoogled-chromium builds with `enable_mdns=false`) |
| `P2PSocketManager::DnsRequest::Resolve()` | `AddressOfLocalName()`: `.local` names are answered from this process, never asked for outside |
| `ENABLE_MDNS` guards on the way of a name (`PeerConnectionDependencyFactory`, `RenderFrameHostImpl`, the interface binders) | removed: the page's request reaches the network service |
| `HttpHeaderInjectionService::HasRules()`, `HttpHeaderInjectionClient::OnTargetBeforeSendHeadersComplete()` | `luzarix::hooks::RequestRules`: a request a rule of `network.rules.set` is about fails or goes out with the rule's headers, web sockets too |
| `WebSocketConnectorImpl::Connect()` | `HeaderClientOfWorkerSocket()`: the rules for web sockets of shared and service workers, which have no frame |
| `GCMClientImpl`, `GCMDriverDesktop::EnsureStarted()`, `GCMProfileServiceFactory` | none: the client of push messages, emptied by ungoogled-chromium, is Chromium's again; the service hears of the product and channel of Chrome |
| `URLRequest::Start()` | none: a name ungoogled-chromium masks (`*.qjz9zk`) fails at once for what the browser asks by itself, as before; a site's request to one is looked up like any other, or the time of the answer would tell the browser |
| `KeyPinningStateChrome` | none: the keys Google built in for sites are enforced, as in builds with Google's branding; a page can load a picture of a pinned site and see it |
| `WorkerFetchContext::CreateResourceLoadInfoNotifierWrapper()`, `ResourceLoadInfoNotifierWrapper::NotifyResourceLoadCompleted()` | `luzarix::worker_requests::ObserverOf()`: while the request log is on, the record of a worker's finished load names the worker, or goes to the browser when no frame is told of it |
