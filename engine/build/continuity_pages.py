"""The sites of `continuity_check.py`: `https://shop.test` with every kind of state a move must keep, and
`https://frame.test` inside it, on a route that leads only to this computer (`local_gateway.py`)."""

from __future__ import annotations

import time
from pathlib import Path

from bound_session import RENEW, START, BoundSession
from engine_session import Pages
from local_gateway import LocalRoute
from reporting_check import certificate

SHOP, FRAME = "https://shop.test", "https://frame.test"
FILLER_ITEMS, FILLER_ITEM_BYTES = 40, 50_000
FILLER_BYTES = FILLER_ITEMS * FILLER_ITEM_BYTES
FILL = f"""<!doctype html><script>
const part = () => Array.from(crypto.getRandomValues(new Uint16Array({FILLER_ITEM_BYTES} / 2)),
  (n) => String.fromCharCode(0x100 + n % 0xd000)).join("");
for (let i = 0; i < {FILLER_ITEMS}; i++) localStorage.setItem("filler" + i, part());
fetch("/report", {{method: "POST", body: JSON.stringify({{filled: localStorage.length}})}});
</script>""".encode()
SET = b"""<!doctype html><script>(async () => {
  document.cookie = 'keep=k1;max-age=86400;path=/';
  localStorage.setItem('token', 't1');
  await new Promise((done) => {
    const r = indexedDB.open('lb', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('s');
    r.onsuccess = () => {
      const t = r.result.transaction('s', 'readwrite');
      t.objectStore('s').put('r1', 'k');
      t.oncomplete = done;
    };
  });
  const frame = document.createElement('iframe');
  frame.src = 'https://frame.test/frame';
  const loaded = new Promise((done) => { frame.onload = done; });
  document.documentElement.append(frame);
  await loaded;
  location.replace('/stay');
})()</script>"""
IN_FRAME = b"<!doctype html><script>localStorage.setItem('framed', 'f1')</script>"
STAY = b"""<!doctype html><script>(async () => {
  for (const key of Object.keys(localStorage)) if (key.startsWith('filler')) localStorage.removeItem(key);
  const idb = await new Promise((done) => {
    const r = indexedDB.open('lb', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('s');
    r.onsuccess = () => {
      const g = r.result.transaction('s').objectStore('s').get('k');
      g.onsuccess = () => done(g.result || null);
    };
  });
  fetch('/report', {method: 'POST', body: JSON.stringify({cookie: document.cookie,
    token: localStorage.getItem('token'), idb, ua: navigator.userAgent, cores: navigator.hardwareConcurrency,
    tz: Intl.DateTimeFormat().resolvedOptions().timeZone,
    screen: [screen.width, screen.height, screen.availWidth, screen.availHeight, devicePixelRatio]})});
})()</script>"""


class Site:
    """The pages over HTTPS (`pages`), what comes without it (`plain`), and the route that leads to them. `trusted` is
    the switch that makes an engine accept the certificate made for this run. `/set` also binds the session to a key of
    the browser (`bound`)."""

    def __init__(self, folder: Path):
        tls, key = certificate(folder)
        self.trusted = f"--ignore-certificate-errors-spki-list={key}"
        self.bound = BoundSession()
        # `/stay` is never cached: the restored tab must ask for it again, so its request shows the session came back
        # and carries the cookies of the moved profile (from the HTTP cache it would make no request at all).
        self.pages = Pages({"/fill": FILL, "/set": SET, "/frame": IN_FRAME, "/stay": STAY, "/again": b"<!doctype html>"},
                           headers={"/set": {"Set-Cookie": "sid=s1; Path=/; HttpOnly; SameSite=Lax",
                                             "Strict-Transport-Security": "max-age=31536000",
                                             "Alt-Svc": 'h3=":443"; ma=86400', **self.bound.registration()},
                                    "/stay": {"Cache-Control": "no-store"}}, tls=tls)
        self.pages.answers = {START: self.bound.answer, RENEW: self.bound.answer}
        self.plain = Pages({"/again": b"<!doctype html>"})
        ports = {443: self.pages.server.server_port, 80: self.plain.server.server_port}
        self.route = LocalRoute({"shop.test": ports, "frame.test": ports})

    def wait(self, reports: int) -> None:
        """Until so many reports came from the pages, in both runs together."""
        if not self.pages.wait(reports, 60):
            raise TimeoutError(f"report {reports} did not come; got {self.pages.reports}")

    def wait_bound(self, seconds: float = 30) -> float:
        """Until the browser has bound the session to its key, which it does beside the page; how long that took."""
        began = time.monotonic()
        while not self.bound.cookies and time.monotonic() - began < seconds:
            time.sleep(0.1)
        return round(time.monotonic() - began, 1)

    def close(self) -> None:
        self.pages.close()
        self.plain.close()
        self.route.close()
