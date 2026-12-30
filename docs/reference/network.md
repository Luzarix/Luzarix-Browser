# Network: gateway, UDP relay, leak model

Every connection of the engine goes through the service's **gateway**, whatever the profile's route is: a proxy, Tor or
none. The engine can reach nothing else: no direct sockets, no name resolution of its own. A proxy or a Tor network that
cannot be reached is an error, never a direct connection (fail-closed).

```
engine network service (closed)                lbd gateway                                internet
  TCP: SOCKS5 to 127.0.0.1:<port>,  ────────►  profile route ──► upstream: HTTP(S) CONNECT
       user = the profile's token                               │ SOCKS4 / 4a / 5 (+ auth) │ Tor │ direct
  UDP: SOCKS5 UDP ASSOCIATE          ────────►               ──► SOCKS5 UDP │ none → refused
  DNS: never local; host names travel inside SOCKS5 ──► resolved by the upstream, or by the gateway (DoH) in direct mode
```

## Gateway

- One listener per engine host on `127.0.0.1`, on a random free port; nothing listens on other interfaces.
- Protocol towards the engine: SOCKS5 (RFC 1928) with user name / password authentication (RFC 1929). The **user
  name is the profile's route token** (`lbc/1` `contexts.open` → `network.token`); the password is empty. A
  connection without a valid token is refused, so other programs on the computer cannot use a profile's proxy. In
  the pooled mode many profiles share a host and its listener; the token selects the route.
- Commands: `CONNECT` (TCP), `UDP ASSOCIATE` and Tor's `RESOLVE` (`0xF0`: the route's way out resolves a name
  for the engine, which never resolves names itself: a direct route with the resolver of `dns_over_https`, a route
  behind a proxy with the resolver its DNS endpoint asks); `BIND` is refused. Addresses arrive as host names (`ATYP` 3)
  or as literal IPs.
- **The engine's end**: each host connects from a loopback address of its own (`127.x.y.z`) and from the ports
  32768-49151, each once in a random order before any comes again (`luzarix/network/own_ports.h`). Windows gives all
  other connections of the computer, those of every program and to every address, ports of one range of 16384, and a
  closed connection keeps its port for up to some minutes: many profiles would use it up, and Windows refuses some of
  the random ports Chrome asks for long before (one connection of 10 000 on a quiet computer, up to 9 of 100 with 7000
  connections open; measured on Windows 11, 2026-12-27). Each refusal was a request, a worker or a page that failed.
  Only the gateway's connections outwards still take ports of that range. Checked by `engine/build/own_ports_check.py`.
- **Route** of a profile: its upstream (the proxy of `network.proxy`, [Tor](#tor) with `network.tor`, or `direct`) and
  its policy (UDP allowed or not). Upstreams: HTTP and HTTPS `CONNECT`, SOCKS4, SOCKS4a, SOCKS5 with authentication and
  UDP, a circuit of the Tor network.
- **Connections kept ready**: a SOCKS5 proxy takes four round trips per connection (reach it, greeting, login,
  target), and one page connects to dozens of hosts. While a profile's route is used, four connections wait logged in,
  so a host costs the last round trip only. One waits 20 s at most; if the proxy has ended it meanwhile, the session
  opens its own. Nothing is asked of the proxy on a waiting connection, so no site sees it.
- **Kill switch**: a session whose upstream fails gets a SOCKS5 failure reply, of which the engine makes the error a
  computer's own network has (Chrome acts on it, its error page shows it, and Network Error Logging tells it to a site
  that asks for reports; an error of a SOCKS proxy would show the proxy there):

  | Reply | When | Error in the engine |
  |---|---|---|
  | `0x02` | the route is blocked: its proxy is missing or down | `ERR_INTERNET_DISCONNECTED` |
  | `0x03` | the way out does not work: the proxy is unreachable, refuses the login, or its TLS fails; an IPv6 address without IPv6 | `ERR_ADDRESS_UNREACHABLE` |
  | `0x04` | the proxy did not reach the target | `ERR_CONNECTION_TIMED_OUT` |
  | `0x05` | the target, or the proxy for it, refused the connection | `ERR_CONNECTION_REFUSED` |
  | `0x06` | a time limit passed | `ERR_CONNECTION_TIMED_OUT` |
  | `0x01` | anything else: the connection broke, the answer is not the proxy's protocol | `ERR_CONNECTION_FAILED` |

  A target the proxy did not reach is asked for once more first: proxies whose exits are home connections lose one now
  and then. A page that knows a closed port or a silent address can time the failure, so it comes as late as in Windows:
  a closed port of a site after 2 s and four ways there and back (Windows asks three more times), a silent address
  after 21 s. When a route's way changes or the run ends, its open sessions close at once, so no stream goes on through
  a way the profile no longer has; the service raises `proxy.health` and `profile.warning`. There is no fallback to a
  direct connection: a profile whose proxy is not in the list does not start.
- **Direct mode** (a profile without a proxy) also goes through the gateway: the same protection, the same
  accounting, one place to audit. Windows itself gives a silent address up. A closed port of this computer is refused at
  once: Windows would ask it three more times and take two seconds, Chrome switches that off for its own sockets, and a
  page can time the answer.
- **This computer behind a proxy**: loopback, the unspecified addresses, their IPv4-mapped forms and the names
  `localhost` and `*.localhost` never go to the proxy. As Chrome asks no proxy for them, and the proxy would find its
  own computer there, `CONNECT` is refused at once (`0x05`), datagrams are dropped and `RESOLVE` answers `127.0.0.1`.
  Local services of this computer are therefore not reachable from a profile behind a proxy: the same open ports would
  tie the profiles of one computer together. Tests: `service/tests/lb-test-proxies/tests/this_computer.rs`.
- **Names**: through a proxy, target names travel to the proxy unresolved (HTTP(S) `CONNECT`, SOCKS4a, SOCKS5);
  only SOCKS4, which carries no names, and direct mode need a lookup, and that goes over DNS over HTTPS (RFC 8484,
  the system's TLS) to the server of the service setting `dns_over_https` (Cloudflare by default), reached at its
  configured addresses so that even its own name is never looked up. Answers are cached for their TTL (30 s – 10
  min). The system resolver is asked only for proxy servers' own names, as any proxy client does — never for a
  site a profile visits; while it does not answer, the address found before serves. Tests:
  `service/tests/lb-test-proxies/tests/names.rs`.
- **Names of the home network** (`router.local`, `printer`): Windows looks for them there and says "no such name" after
  more than two seconds; a name server on the internet says so at once, and a page that looks around the network can
  time it. The gateway answers them itself, as late; they never leave. Test:
  `service/tests/lb-test-proxies/tests/home_names.rs`.
- **The life of a connection** is the one of a direct connection: quiet ones are asked every 45 s whether they are still
  there, as Chrome asks its own (routers forget a connection that says nothing for some minutes, and the engine's
  questions reach only the gateway); one a site closed is closed for the engine, one that broke is reset. Closed in
  order, half of an answer without a length would pass for a whole one. It leaves from a random port, as Chrome's own
  sockets for connections and for QUIC: a server sees the ports of a profile without a proxy, and Windows gives other
  programs one after another. Tests: `lb-upstream` `dial.rs`, `udp.rs`,
  `service/tests/lb-test-proxies/tests/broken_connections.rs`.
- **Accounting**: bytes in and out, sessions open, opened and refused, per route (one route per profile run).
- **Limits**: 8192 open sessions per service, 10 s for the engine's SOCKS5 handshake, one 64 KiB buffer per
  direction and session — nothing allocates per packet (`service/benches/lb-gateway-bench`).
- Code: `lb-socks` (messages), `lb-upstream` (the ways out), `lb-gateway` (listener, sessions, routes);
  in-process test proxies of every type in `service/tests/lb-test-proxies`.

## Tor

A profile with `network.tor` leaves through the Tor network (ADR
[0029](../development/adr/0029-profiles-go-through-tor.md)). The client is part of the service; it opens no port and
starts no program.

- **Connecting.** The client connects when the first profile needs it and rests a minute after the last one. `tor.status`
  and the event `tor.state` tell the stage (`off`, `connecting`, `ready`, `failed`), the percent and what holds it up:
  `offline`, `blocked` (the network does not let Tor through), `clock` (Tor needs the right time) or `other`. A profile
  started meanwhile waits (`starting` with `waiting_for: tor`) and goes on by itself. When the client gets no further for
  90 seconds it gives up: the profile goes back to `stopped` with the reason and raises `profile.warning`
  `network.tor_unavailable` (`problem`, `detail`).
- **One circuit.** Everything a running profile opens goes through one circuit, which no other profile uses. A site that
  stays silent does not end it, so a visit has one address from beginning to end. When a relay on the way fails, what is
  open breaks off and the next circuit leaves in the same country; the service looks at its address and writes it down.
- **A lost connection.** What is open breaks off, and what is asked for waits. A client that was cut off remembers for
  minutes that no relay answered. When a circuit takes longer than 15 seconds, the service therefore makes the client
  anew with the relays it begins with, and goes on a few seconds after the connection is back.
- **The country.** `network.tor.country` names the country of the exit, and the profile leaves in no other. Without one
  the first exit decides: its country is pinned with the profile's clock and languages, and later circuits prefer it.
  `tor.countries` lists the countries with exits. A country without an exit is an error.
- **The exit.** Before the engine starts, the address the exit shows is looked up ([below](#geo-values)). Tor's own list
  of places and the GeoIP database differ now and then, and some exits answer nobody: up to four are looked at.
- **Another address.** `profiles.change_exit` takes another exit in the same country. What is open ends.
- **What Tor does not carry.** UDP: HTTP/3 is off and WebRTC behaves as in a network that blocks UDP. IPv6: names have
  no IPv6 addresses. Port 25 and others that exits close.
- **Names** go to the exit unresolved, or to a resolver over HTTPS through the same circuit. `.onion` names do not
  resolve, as in every Chrome (RFC 7686), and are asked of nobody.
- **What a site sees.** The addresses of Tor's exits are public. A site knows that a visitor comes through Tor, and some
  ask for a captcha or refuse. The provider of this computer's connection sees that Tor is used, not what for.

Its files, the list of relays and the relays it begins with, are in `<data>/tor`. Code: `lb-tor`, `lb-service`
`runtime/tor_wait.rs` and `tor_exit.rs`; tests with a network in memory: `lb-test-proxies` `tests/tor_way.rs`,
`lb-fake-engine` `tests/tor.rs`.

## UDP relay

One path for all UDP of the engine (QUIC and WebRTC peer-to-peer): the network process's UDP socket factory opens a
SOCKS5 `UDP ASSOCIATE` to the gateway for each socket.

1. The engine sends `UDP ASSOCIATE` on an authenticated TCP control connection; the gateway answers with the
   address of a UDP port bound on `127.0.0.1` for this association. Only the engine's source (the one it declared,
   or the first loopback sender) is accepted on that port.
2. Datagrams between the engine and that port carry the SOCKS5 UDP header (`RSV`, `FRAG` = 0, `ATYP`, destination,
   data); fragments (`FRAG` ≠ 0) are dropped. The datagrams are opaque: QUIC and WebRTC look the same.
3. The gateway relays them through the upstream's own SOCKS5 UDP association (the proxy's exit IP is what peers
   see), or directly in direct mode. A route without UDP (Tor, HTTP, HTTPS, SOCKS4 proxies, or a SOCKS5 proxy that refuses
   `UDP ASSOCIATE`) answers with reply `0x07` (command not supported) and the refusal is counted for the route; a
   blocked route answers `0x02`.
4. The association ends with its TCP control connection, after 5 minutes without a datagram, or when the route
   changes. When the proxy ends its own association, the gateway opens the next one there: QUIC and WebRTC go on from
   another port of the exit, as behind a router that forgot the old one. When it cannot, the engine's association ends
   too, and the engine's socket fails, so QUIC goes over to TCP at once instead of sending into nothing.

Whether a proxy carries UDP is asked by `proxies.check` and before every run of a profile (`state.json`
`resolved.exit.udp`). The probe (`lb-udp-relay` `has_udp`) sends a STUN Binding Request through the proxy, because many
proxies accept `UDP ASSOCIATE` and relay nothing, and asks again when a datagram is lost. The answer names the address
datagrams leave from. When it is not the one connections leave from, the route counts as one without UDP: at home both
leave from one address, and HTTP/3 or WebRTC would show a site the second. Code: `lb-udp-relay`; tests: QUIC (quinn)
through the gateway and a UDP-capable test proxy in `service/tests/lb-test-proxies/tests/udp_relay.rs`.

## QUIC and WebRTC

- **QUIC / HTTP/3** as in a real Chrome (ADR [0006](../development/adr/0006-transparent-network-mode.md)): the engine
  runs in the *transparent* mode — no proxy configuration; every transport socket of its network process is a SOCKS5
  CONNECT through the gateway to the destination's address, every datagram socket (QUIC, WebRTC) goes through the UDP
  relay, and Chrome's own DNS client asks the route's **DNS endpoint** (`127.0.0.1`, UDP and TCP) directly — never
  through the relay, whose proxy would look for that address at its own end, or carries no UDP — which forwards each
  query unchanged through the route's way out to a public resolver over DNS over HTTPS (port 443; plain port 53 is
  blocked on many networks). All questions of a route travel in one lasting HTTP/2 connection; an answer is kept as long
  as it says and the same question at the same time is asked once, as by a home router. Proxies whose exits are home
  connections stall or refuse for seconds now and then (12 of 60 on 2026-12-26), so a connection that is not open after
  1, 3 and 6 seconds gets another one beside it, at the resolver's two addresses in turn, and the first that stands is
  taken; one that ends is replaced, and its questions are asked again. Another way out starts with nothing kept.
  Chrome waits for a name about three times as long as the slowest of the last hundred took, on a quick line less than
  0.2 s, so the service goes before ordinary programs for the processor (`lb_platform::precedence`), as the network in
  Windows' kernel does. Chrome often gives up an HTTPS record that takes longer than the addresses and closes the
  question's socket; the answer that comes later ends nothing for the other questions. (Until 2026-12-26 it ended the
  endpoint, and the engine went on with names from `RESOLVE` alone: no HTTPS record, so no ECH and no HTTP/3 at the
  first connection. `engine/build/leak_check.py` counts such names.) Chrome makes every protocol choice itself (Alt-Svc,
  HTTPS records, racing); a route without UDP makes QUIC fail and Chrome uses TCP, as where a network blocks UDP. The
  network features Google has launched to every Chrome of the version hold here too (`core/chrome/launches.h`): after a
  failure HTTP/3 is tried again after 10 s instead of 5 min, and a connection begins with the first address DNS gives.
  Checked by
  `engine/build/http3_check.py`; names behind an HTTP proxy and behind a SOCKS5 proxy with UDP by
  `engine/build/names_check.py`: the page loads, the resolver behind the proxy was asked, and the proxy saw tunnels
  only.
- **WebRTC** modes (`network.webrtc`):

| Mode | What a site sees | When |
|---|---|---|
| `auto` (default) | as Chrome at home; when the proxy carries no UDP, as Chrome in a network that blocks UDP: its `.local` host candidate, and no address outside | always sensible |
| `proxy_udp` | real UDP through the proxy; candidates carry the proxy's exit IP, like a real device behind that IP | proxy with UDP |
| `tcp_only` | as Chrome under the policy `disable_non_proxied_udp`: no candidates, which few computers show | by choice |
| `disabled` | no candidates, as Chrome under an enterprise policy | by choice |
| `direct` | plain WebRTC | only on a direct route |

**The local network as in Chrome.** A page without permissions sees one host candidate behind a random `<uuid>.local`
name. The names live in the engine's network process and are resolved there, for every page of the profile; nothing is
announced or asked for in the local network. Once the microphone or the camera is allowed, Chrome shows local
addresses: the page then gets the profile's own one — drawn from its seed out of the default pools of home routers, the
same on every computer — and never an interface of this computer. Two connections of one profile reach each other
through these candidates (the datagrams stay on loopback). With an IPv6 exit, WebRTC addresses and the IP agree. Checked
by `engine/build/webrtc_check.py` against the candidates of a real Chrome.

A TCP connection has an address of its own too: `RTCPeerConnectionIceErrorEvent` of a TURN server asked over TCP names
it as Chrome writes it (`192.168.1.x`), with its port. The engine's connections go to the gateway from a loopback
address, which at home only a proxy on the computer gives; `TransparentTcpSocket` therefore says the profile's own
address, as the datagram sockets do, and a port of the range Windows gives. Checked by `engine/build/leak_check.py`.

## IPv6

At home IPv6 is there as a whole — names, connections, datagrams — or not at all. Two things break that:

- **Proxies**: many relay datagrams over IPv6 and refuse every connection to an IPv6 address (2026-12-26: 13 of 13 of
  one provider). A site then meets an IPv6 address in WebRTC that no page ever comes from.
- **The engine**: Chrome looks whether the computer has a way to the internet over IPv6 and asks for the IPv6 addresses
  of names only then. ungoogled-chromium took that look out and always asks. A site with its own name server sees the
  question; and every connection to a site with both addresses begins with one that the proxy refuses.

So a route has IPv6 or it has none (`Upstream::carries_ipv6`). Behind a proxy it has when, at the measuring of its exit,
a connection to an IPv6 address opened and told an IPv6 address of the exit, which is then one of the `ips` of
`resolved.exit`; a name the proxy itself looked up proves nothing. Without a proxy the system is asked as Chrome asks
it, at every question. On a route without IPv6 the DNS endpoint answers questions for IPv6 addresses itself, with none;
connections to them are refused at once, as on a computer that has no IPv6; datagrams to them are dropped. Code:
`lb-upstream` `carrying.rs` and `own_ipv6.rs`, `lb-gateway` `names`, `lb-udp-relay` `engine_side.rs`,
`lb-proxy-check` `route.rs`; test: `lb-test-proxies` `tests/ipv6.rs`.

## Reports to sites

A site may ask browsers for reports (Reporting API, network error logging) and Chrome sends them. ungoogled-chromium is
built without both, which a site can tell: the report never comes. The engine is built with them as Chrome is
(`enable_reporting`), the reports go through the profile's route. Checked by `engine/build/reporting_check.py`.

## Geo values

Before a profile's first run the service resolves its `auto` locale values from the route's exit and pins
them in `state.json` `resolved`. Before every later run it looks at the exit again, which takes as long as the quickest
answer of an IP service through the route:

| What it finds | What happens |
|---|---|
| The same address, or another one in the same country and time zone | the values stay; the addresses and UDP are written down |
| The profile has another route than the values came from | every value is resolved anew |
| The exit is in another country or time zone | the same, and `profile.warning` `network.exit_moved` (`from`, `to`) |
| No answer | the values stay |

Beside every start behind a proxy, without waiting for it, the service asks for the system of the device the proxy
leaves by (below, "The system of the exit"). Another one than the profile's raises `profile.warning`
`network.exit_system` (`exit`, `profile`). Code: `runtime/exit_system.rs`.

A clock or a language of another place than the address is what sites compare first, so `auto` follows the route. A
transferred profile keeps its values with its proxy; a recipient who gives it a proxy in another country is warned at
the import. While a profile runs, the check of its proxy every 5 minutes raises the same warning. Values the user set
themselves never change. Code: `lb-service` `runtime/exit_values.rs`; test: `lb-fake-engine` `tests/geo_pin.rs`.

1. **Exit IP**: the services of the setting `ip_check_services` (default: api.ipify.org, checkip.amazonaws.com,
   icanhazip.com, ifconfig.me) are asked at once through the route itself; the address most of them report wins,
   IPv4 and IPv6 separately. A wrong or silent service changes nothing.
2. **Place**: the exit IP in the GeoIP database — the user's own MaxMind-format file (`geoip_database`) or DB-IP
   Lite City (CC BY 4.0, attribution in `NOTICE` and the About screen), downloaded to `<data>/catalog/geoip/` when
   the service starts without one and replaced by each month's edition; the newest copy on disk serves meanwhile.
3. **From the place**: `navigator.languages` and the keyboard of the country (`lb-locale`: what Chrome starts with on
   the usual computer there, e.g. `de-DE, de, en-US, en`), the font and voice sets of that language, the time zone (the
   database's own, else that of the nearest city of the country), and a position near the city centre — a random offset
   within the database's accuracy (at most 25 km), the same for the same profile seed, reported with a Wi-Fi-like
   accuracy of 25–150 m. The zone has the name Chrome on Windows gives it (`Asia/Calcutta`, not `Asia/Kolkata`;
   `Europe/Berlin` in the whole of Germany), because Windows knows fewer zones than IANA; the tables of cities and
   names are made by `tools/geo/make_zone_tables.py`.
4. **UDP**: without a proxy UDP goes out directly; through one, a STUN Binding Request must be answered and name the
   exit's own address (`resolved.exit.udp`). Without it HTTP/3 is off and the gateway refuses the engine's UDP. Both are
   asked for together: a provider may move an idle session to another exit with its first UDP association (2026-12-25:
   5 of 8 idle sessions, at the very association; connections alone moved none), because the first device carries no
   UDP. When datagrams leave from elsewhere, connections are asked once more, so that the values belong to the exit the
   profile stays with. An association that stays silent or is refused is followed by a second one before the route
   counts as one without UDP: a run that begins without it has no HTTP/3 and no WebRTC address outside until its end.
   Code: `lb-proxy-check` `route.rs`, `lb-udp-relay` `probe.rs`.

A proxy that says nothing is asked three times, 8 seconds each. When it stays silent, a profile without values yet does
not run: it goes back to `stopped` with the reason and raises `profile.warning` with the message key `network.no_exit`
(argument `reason`). Sites would see a clock and languages (`en-US` / `UTC`) of another place than its address, and a
run that begins without knowing whether the proxy carries UDP stays without it. A stop during the wait ends it at once.
A profile whose languages and time zone the user has set runs, and one whose values are known keeps them. Without a
proxy, or when only the place of the address is not known, the profile runs with the fallbacks, raises
`network.geo_unresolved` (argument `reason`), and the next start tries again. Code: `lb-geo`; tests with a
generated database of documentation address ranges (`tools/geo/make_test_mmdb.py`).

## Proxy checks

`proxies.check` (and the manager's Check button) asks through the proxy: how long a connection through it takes,
the exit IP by the same majority vote as above, the exit's place in the GeoIP database, whether UDP is answered
through it and leaves from the same address, whether it resolves names itself (all types but SOCKS4) and whether
connections to IPv6 addresses open through it. A failed check has its `reason` (`unreachable`, `auth`, `refused`,
`protocol`, `resolve`, `no_exit`) and the error's own text. `service` names one "what is my IP" service to ask instead
of the ones of the settings; the manager offers the common ones and an address of the user's own. The proxy is asked
first: a dead one is reported within 8 seconds, and the database is downloaded (once for everybody who waits) only when
a proxy has answered. The system of the exit is asked for with it. A listed proxy keeps the result as `last_check`.
`proxies.rotate` calls a mobile proxy's rotation link (directly, never through the proxy) and checks again. Every 5
minutes the proxies of running profiles are checked, four at a time; a change between working and failing raises
`proxy.health`. `proxies.import` reads any number of lines with one write and reports each rejected line (not a proxy,
already listed). Code: `lb-proxy-check`.

### The system of the exit

A proxy ends the browser's TCP connection and opens its own, so a site sees the handshake of the proxy's device: the
order of the TCP options and the TTL tell Windows, Linux / Android and Apple apart. A Windows page over a Linux
handshake may be taken for a proxy, whatever else fits. On anti.bot (2026-12-25, 21 runs with a verdict) all 11 visits
through Linux exits were marked, the 10 through Windows ones began without a mark; one of these got it when the proxy
changed its address during the visit. It is not the only cause: genuine Chrome behind the same proxies without UDP (no
HTTP/3, no WebRTC) was marked through Windows exits too, 6 of 6. The browser cannot change the handshake, only another
proxy can. HTTP/3 has no such handshake, but sites open with TCP.

`tls.peet.ws/api/all` and `tcpip.incolumitas.com/classify` show a caller its own handshake; the check asks the first of
them through the proxy, the other when the first gives no answer within 2.5 seconds (`last_check.system`: `windows`,
`linux`, `apple`), again only when the exit address changed. They learn the proxy's address and nothing of the profile.
With `service` given, only that service is asked. Code: `lb-geo` `exit_system.rs`.

### Proxies that change their address

An address the checks saw come and go, without `proxies.rotate` between them, lasted at most the time between its
neighbours; `last_check.exit_lasts_s` keeps the shortest such time (`exit_after`: since when the present address can be
there). One change alone says nothing: a home connection gets another address once a day. Such proxies are for reading,
not for accounts: a site that knows the visitor by the address sees another one every few minutes. The manager marks
them.

What is open when the address changes stays on the old one at the proxy, what opens then leaves from the new one: a site
would see one visit from two addresses, and WebRTC another than the page. At home that cannot be: a router that gets
another address takes every connection with it. So does the gateway:

- When a running profile has opened a connection or an association, the service asks where the route leaves, every 2
  seconds at most: one datagram to a STUN server through a new association (one IP service every 15 seconds when the
  proxy carries no UDP). While nothing opens, everything is on one address and nothing is asked.
- When the next answer names the same new address, the open sessions go along; the full check of the proxy comes after.
  A connection ends as soon as it carries nothing for two seconds, so what is being loaded comes to its end; Chrome
  opens the next one. One of QUIC too: a server goes on counting a QUIC connection to the address it began from
  (Cloudflare, 2026-12-25). WebRTC's association stays with the engine and goes on through a new one of the proxy, so a
  call goes on as behind a router with another address.
- An exit that no second look finds again is not followed, and after three of them in turn the watch ends: such a proxy
  gives every connection an address of its own.
- The profile's record keeps the new address. Another country raises `network.exit_moved`; clock and languages follow at
  the next start.

Code: `lb-service` `runtime/exit_watch.rs`, `lb-gateway` `exit_move.rs`; test: `lb-test-proxies` `tests/exit_move.rs`.

## Leak model

What must never happen, and the engine change that prevents it (patches `30-network`):

| Leak | Prevention |
|---|---|
| A TCP or UDP socket to anything but the gateway | the network process allows sockets only to the gateway's address; anything else fails with `ERR_ACCESS_DENIED` and a line in the engine's log, which the checks read |
| A DNS query past the gateway (system resolver, DoH, multicast DNS) | Chrome's DNS client knows one server, the route's DNS endpoint; the system resolver is never asked, multicast DNS is not built in |
| A proxy setting from the system (PAC, WPAD, system proxy) | behind a gateway the computer's settings are not read and no proxy is searched for (`system-proxy.patch`); a proxy extension still works, through the gateway |
| Background services that phone home | off, one by one ([below](#background-services)); whatever remains still goes through the gateway |
| The real IP through WebRTC | the modes above; candidates only with the exit IP and the profile's own local address |
| The real IPv6 address | no direct sockets at all, so nothing of the host's addresses is reachable |
| One profile's route used by another | per-profile token; the token never leaves the service and the engine |

## Background services

Chrome talks to Google's servers on its own account. Such a request would go through the profile's proxy, cost its
traffic and tell the exit's network that this browser is no Chrome of its user, so every service is off. The check
`background` (`engine/build/background_check.py`) runs an engine as the service starts it on a route that leads only to
two test pages and writes down every name asked for and every address connected to: first an idle profile, then a page
that makes Chrome turn to each service. Nothing but the pages' own names may be asked for, until a page with the
permission for notifications subscribes to push messages.

| Service | How it is off | What the check does |
|---|---|---|
| Component updates | ungoogled-chromium: no update request is built | the updater is told to begin at once |
| Variations (field trials) | ungoogled-chromium: no seed is fetched; the launches pages and servers can see come from the engine (`chrome-launches.patch`) | idle; the pages' side: `chrome_surface` |
| Safe Browsing | built without (`safe_browsing_mode=0`) | a downloaded program, a sent password |
| Push messages (GCM) | as in Chrome (`push-messages.patch`): the client starts with the first subscription of a site the person gave notifications | idle and busy; then a subscription, which asks for the push service and nothing else |
| Sync, sign-in | ungoogled-chromium: no Google account in the browser, no API keys | idle |
| Translation | ungoogled-chromium: off, its ranking model is not fetched | a page in another language |
| Spelling dictionaries | not downloaded; the spelling checker of Windows works | misspelled text in a language without a dictionary |
| Network time, captive portal detection, certificate reports | ungoogled-chromium: off | a site with a bad certificate |
| Domain reliability, crash reports, WebRTC logs, metrics | ungoogled-chromium: off or not built | idle and busy |
| Search for a proxy (PAC, WPAD) | `system-proxy.patch` | idle: the name `wpad` |
| Multicast DNS, search for Cast devices | built without (`enable_mdns=false`) | sockets: `closed_network`, `leaks` |

One service stays on, as in Chrome: extensions from the Chrome Web Store are updated by Chrome's own updater, one
request to Google at a profile's start and about every five hours, through the profile's route. Every profile has such
an extension ([ADR 0016](../development/adr/0016-the-extension-every-chrome-has.md)).

What only Google's own servers can see is left as it is: Google Chrome adds headers to requests for Google's sites
(`X-Browser-Validation` and its companions) that prove Google built it. They are not sent and not imitated, like the
signature of Widevine's host. reCAPTCHA v3 gave this browser the score of genuine Chrome without them (2026-12-25).

Two more parts of Chrome reach a server because a site asks for it, as in Chrome: push messages (Google's push service,
through the profile's route, once a site has a subscription) and a sign-in through the browser (FedCM; the service the
site names). The `Reporting-Endpoints` and `NEL` reports of *sites* stay on too (check `reporting`).

ungoogled-chromium masks the addresses of Google, YouTube and others in the sources (`google.com` becomes
`9oo91e.qjz9zk`), so that a service nobody thought of reaches nothing. The mask stays on everything the browser would
call by itself. Where a page, a server, an extension or the person meets a name, the build puts the real one back
(`engine/patches/site-names.list`, `engine/build/site_names.py`); the check `words` compares the answers with Chrome's
and looks for masked sentences in the program.

## Leak tests

In CI and behind the manager's "Check" button (`tests/leaks/`):

- **Socket audit**: during a test, the OS socket tables (Windows `GetExtendedTcpTable` / `GetExtendedUdpTable`,
  macOS `proc_pidinfo`) by the PIDs of the engine's processes: only the gateway's address is allowed.
- **DNS**: in a test build the counter of system resolver calls is 0; DNS, DoT and DoH attempts are caught by the
  socket audit.
- **WebRTC**: a local STUN server reached through the proxy: candidates carry only the exit IP; with the microphone
  allowed, only the profile's local address.
- **Online** (on demand and nightly): WebRTC and DNS leak pages of public test sites.

`profiles.check_leaks` does the same for one running profile, on the user's request (about ten seconds):

- a blank background tab gathers WebRTC candidates against a public STUN server and asks for a random name under
  `example.com`; its script runs in an isolated world, open pages do not notice it and the history stays clean;
- **connections**: the sockets of the engine's processes, read all that time, lead only to the profile's gateway and
  its DNS endpoint; UDP sockets stay on loopback;
- **WebRTC**: no address of this computer in the candidates (`leak`); a public address that is not the exit's is
  reported as `differs`;
- **DNS**: the random name is not among the names this computer's resolver keeps, where it would be found even without
  an answer.

Run: `python engine/build/leak_check.py --out <folder> [--minutes 10]` — the engine as the service runs it
(gateway in the transparent mode, the route in the host's environment, `contexts.open` over `lbc/1`), a local STUN
server, a scripted browsing session over real sites with the socket tables sampled all the time; the verdict lists
every leak by kind (`leaks.json`).
