"""Which windows a page gets that asks for one (`drift_check.py`): a page reads the size and the place of every window
it opens, and without a size of its own Chrome takes that of the window before it."""

from __future__ import annotations

import json
from typing import Protocol

from engine_session import Pages

WAIT_S = 120
SWITCH = "--disable-popup-blocking"   # nobody clicks here
WAYS = {"no size": "popup", "only a width": "width=400", "only a place": "popup,left=100,top=100",
        "larger than any screen": "popup,width=9000,height=9000", "tiny": "popup,width=20,height=20",
        "outside the screen": "popup,width=400,height=300,left=9000,top=9000",
        "a size and a place": "popup,width=500,height=400,left=300,top=200"}
READ = """const read = () => ({outer: [outerWidth, outerHeight], inner: [innerWidth, innerHeight],
  at: [screenX, screenY], bars: [toolbar.visible, menubar.visible, scrollbars.visible, statusbar.visible]});
const tell = (way) => fetch('/report', {method: 'POST', body: JSON.stringify({way, ...read()})});
const settled = () => new Promise((resolve) => setTimeout(resolve, 700));"""
OPENER = f"""<!doctype html><meta charset="utf-8"><title>windows</title><script>{READ}
(async () => {{
  await settled();
  await tell('the page itself');
  for (const [way, features] of Object.entries({json.dumps(WAYS)})) {{
    const opened = open('/window.html?' + encodeURIComponent(way), '', features);
    while (opened && !opened.closed) await new Promise((resolve) => setTimeout(resolve, 50));
  }}
}})();</script>"""
OPENED = f"""<!doctype html><meta charset="utf-8"><title>window</title><script>{READ}
settled().then(() => tell(decodeURIComponent(location.search.slice(1)))).then(() => close());</script>"""


class Opens(Protocol):
    def start(self, url: str) -> None: ...

    def stop(self) -> None: ...


def windows(session: Opens) -> dict[str, dict]:
    """By the way it was asked for, what each window told of itself; nothing when one of them did not."""
    server = Pages({"/": OPENER.encode(), "/window.html": OPENED.encode()})
    try:
        session.start(server.url("/"))
        server.wait(len(WAYS) + 1, WAIT_S)
    finally:
        session.stop()
        server.close()
    if len(server.reports) <= len(WAYS):
        return {"error": "timeout"}   # as a probe says it: the visit is made again
    return {report.pop("way"): report for report in server.reports}
