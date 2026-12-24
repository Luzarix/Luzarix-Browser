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
