# Proxies

The service keeps one list of proxies; a profile names one of them. Reference: [`network.md`](../reference/network.md).

<!-- example: examples/proxies.py -->
```python
"""Proxies: import a list, check, rotate, give a profile its proxy, check a running profile for leaks."""

import os
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from luzarix_browser import ApiError, Client


# Your proxy. The second line of the list below is only there to show the other form of an address.
ADDRESS = os.environ.get("GUIDE_PROXY", "socks5://proxy.example:1080")


class Rotation(BaseHTTPRequestHandler):
    """Stands for the rotation link a mobile proxy's seller gives you."""

    def do_GET(self):
        self.send_response(200)
        self.end_headers()

    def log_message(self, *_args):
        pass


rotation = ThreadingHTTPServer(("127.0.0.1", 0), Rotation)
threading.Thread(target=rotation.serve_forever, daemon=True).start()

with Client.connect(client="guide/1.0", events=["profile.state", "proxy.health"]) as browser:
    # One proxy per line; a line that is no proxy is reported, the others are added.
    # `import` is a word of Python, so the method is called by its name.
    imported = browser.call("proxies.import", {
        "text": ADDRESS + "\nproxy.example:8080:user:secret\nnot a proxy",
        "default_protocol": "http",
        "tags": ["guide"],
    })
    print("added:", len(imported["added"]), "skipped:", imported["skipped"])
    proxy = imported["added"][0]["id"]

    check = browser.proxies.check(proxy=proxy)
    print("works:", check["ok"], "exit:", check.get("exit"), "error:", check.get("error"))

    browser.proxies.update(proxy=proxy, name="mobile",
                           rotate_url=f"http://127.0.0.1:{rotation.server_port}/change-ip")
    rotated = browser.proxies.rotate(proxy=proxy)
    print("after rotation, works:", rotated["ok"])

    browser.profiles.create(meta={"name": "Proxied"}, network={"proxy": proxy, "webrtc": "tcp_only"})
    try:
        browser.proxies.delete(proxy=proxy)
    except ApiError as refused:
        print("delete refused:", refused.kind)

    browser.profiles.start(profile="Proxied")
    state = browser.wait_event("profile.state", lambda p: p["status"] in ("running", "crashed", "stopped"),
                               timeout=120)
    print("status:", state.params["status"])
    report = browser.profiles.check_leaks(profile="Proxied")
    for finding in report["findings"]:
        print("leak check:", finding["check"], finding["verdict"])
    browser.profiles.stop(profile="Proxied")

    browser.profiles.delete(profile="Proxied")
    for added in imported["added"]:
        browser.proxies.delete(proxy=added["id"])

rotation.shutdown()
```

## What to know

- **The example** takes its proxy from the variable `GUIDE_PROXY`.
- **Addresses.** `protocol://[user:pass@]host:port` with `http`, `https`, `socks4`, `socks4a` or `socks5`;
  `proxies.import` also reads `host:port:user:pass`. Passwords are never returned by the API.
- **Check** returns `ok`, the exit's IP and country, the delay, whether UDP and name resolution go through the proxy,
  IPv6, or the `error`. A listed proxy keeps the last result. **Rotate** calls the proxy's `rotate_url`, then checks.
  Proxies of running profiles are checked every few minutes; a change raises the event `proxy.health`. Every step of a
  check has 8 s, so a proxy that does not answer can take a minute to be called dead.
- **What is routed.** Every connection of the engine goes through the service's gateway, with a proxy or without one.
  Through a proxy, names are resolved by the proxy (SOCKS4, which carries no names, is the exception). A proxy that
  fails is an error: there is no fall back to a direct connection.
- **UDP** (QUIC, WebRTC) goes through a SOCKS5 proxy that relays it; with other proxies Chrome uses TCP, as on a
  network that blocks UDP. `network.webrtc` chooses what WebRTC shows
  ([the table](../reference/network.md#quic-and-webrtc)).
- **Leak check.** `profiles.check_leaks` on a running profile takes about ten seconds and answers three findings:
  `connections` (only the gateway is reached), `webrtc` (the addresses a page would see), `dns` (this computer's
  resolver was not asked). Each is `ok`, `differs`, `leak` or `unknown`.

## Tor instead of a proxy

A profile can go through the Tor network. In the manager choose **Tor** under **Connection**; for a program it is the
`network` section:

```python
browser.profiles.create(meta={"name": "Reader"}, network={"tor": {"country": "DE"}})
```

- **It takes a moment.** The program connects to Tor when the first profile needs it. A profile started meanwhile waits
  and opens by itself; `tor.status` and the event `tor.state` tell how far it is.
- **One address per run.** All pages of a profile leave from one address, another profile gets another one. `{"tor": {}}`
  leaves the country open; clock and languages follow the exit. `profiles.change_exit` gives a running profile another
  address in the same country.
- **Sites know Tor.** They do not see your address, but the addresses of Tor are public: some sites ask for a captcha or
  refuse. An account that has to be trusted needs a good proxy.
- **It is slower than a proxy** and carries no UDP: no HTTP/3, and calls on sites may not work.
- **Your provider sees that you use Tor**, not what for. In a network that blocks Tor the profile does not start and says
  why. It never connects another way.
- `.onion` sites do not open. Use Tor Browser for them, and whenever being anonymous matters more than keeping an account:
  there all users look alike, here every profile has a look of its own.

## Limits

- The check looks at one profile at one moment, from this computer. It is not a test of what a site can infer from the
  proxy itself (its address, its open ports, its delay).
- The exit's country and time zone come from a GeoIP database, which can be wrong for some addresses.
