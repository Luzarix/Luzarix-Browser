# What Luzarix Browser connects to by itself

The project has no server of its own, no accounts and no telemetry. We do not learn who uses the program, which profiles
there are or what they open. Profiles, passwords, cookies and logs stay in the data folder of the computer
(`%LOCALAPPDATA%\Luzarix Browser`; of a [portable copy](guides/portable.md) in its own folder). The sites a profile opens see what its user shows them.

The program makes the following connections by itself. The other side learns the address the request comes from and what
is listed here.

| Where to | What for | When | What it learns | Switch in `service.settings` ([api.md](reference/api.md)) |
|---|---|---|---|---|
| `github.com`, releases of this project | new versions of the program | the manager starts, then every 6 hours | the program's version | in the manager: Settings |
| `github.com`, releases of this project | new engines and their list | the service starts, then every 6 hours | nothing else | `engine_updates` |
| `update.googleapis.com` | Widevine for protected video, the extension every Chrome has, the lists every Chrome gets between its versions (certificate rules, revoked certificates, trust token keys, notification rules, sites that may play sound), Chrome's translation on the device | the service starts, then once a day | the names of these components and their versions, as from every Chromium browser | `widevine`, `translation_models`; the other two have none |
| `download.db-ip.com` | the table of places by address | there is none yet, then once a month | nothing else | a table of your own: `geoip_database` |
| relays of the Tor network | the list of relays and the connection of profiles that go through Tor | a profile that goes through Tor starts, and until a minute after the last one stopped | that this address uses Tor | none: without such a profile there is no connection |

These go **through the profile's own connection**, so the other side sees the address of its proxy or its exit from Tor:

| Where to | What for | When | Switch |
|---|---|---|---|
| `api.ipify.org`, `checkip.amazonaws.com`, `icanhazip.com`, `ifconfig.me` | the address the profile has outside | a profile starts; every 5 minutes behind a proxy; a proxy is checked; a profile gets another exit from Tor | `ip_check_services` names others |
| Cloudflare's STUN servers | whether the connection carries UDP | the same | none |
| `tls.peet.ws`, else `tcpip.incolumitas.com` | the system of the device a proxy leaves by | a profile with a proxy starts; a proxy is checked | none |
| `cloudflare-dns.com`, a resolver over HTTPS | the addresses of the names a page asks for | while a profile runs | `dns_over_https` names another |

The engine is built without Chromium's own calls to Google: no sign-in, no Safe Browsing, no usage statistics, no crash
reports, no search suggestions. `engine/build/closed_network_check.py` and `leak_check.py` watch its connections in
every build. The window of the manager is drawn by Microsoft's WebView2, a part of Windows with settings of its own.

Addresses in the table are those of the code: `lb-geo`, `lb-udp-relay`, `lb-engine-store`; those of Tor's first relays
come with its client. Whoever adds one adds it
here.
