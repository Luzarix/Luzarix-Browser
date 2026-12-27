"""What a page can make Chrome or Windows open over it, in an offscreen host: printing, a link to a program of the
computer, the share sheet, the picker of a screen, a passkey, the choice of a device, a color, a screen to cast to or a
wallet, a notification.

Pass: nothing appears on the desktop; every window ends as when a person closes it, after a person's time, with the
error Chrome gives, and the page hears that its window was not the active one meanwhile; the scripts of a page that
prints go on, in the order genuine Chrome 159 has (measured with its preview cancelled by hand); a link to a program
that is not part of Windows does nothing; a page may not open the addresses Windows starts Chrome with, Google's and
not Chromium's; a notification is there until the page closes it; the person of the profile is present, whatever the
owner of the computer does.

Usage: python engine/build/unseen_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route
from offscreen_popups import on_screen
from tracer_check import MODEL
from work_folder import work_folder

PROFILE = "00000000-0000-4000-8000-00000000b40a"
PAGE = b"""<!doctype html><meta charset="utf-8"><title>unseen</title>
<body style="margin:0;height:100vh;cursor:pointer">text<script>
window.done = {}; let heard = [];
for (const kind of ["blur", "focus", "beforeprint", "afterprint"]) {
  addEventListener(kind, (event) => { if (event.target === window) heard.push(kind); });
}
matchMedia("print").addEventListener("change", (event) => heard.push(`print: ${event.matches}`));
const pause = (ms) => new Promise((go) => setTimeout(go, ms));
const link = (address) => {
  const a = document.body.appendChild(Object.assign(document.createElement("a"), {href: address}));
  a.click(); a.remove(); return pause(6000);
};
const steps = {
  print: () => print(),
  program: () => link("ms-settings:none"),
  stranger: () => link("lbnobody:none"),
  schemes: () => ["google-chrome:none", "chromium:none"].map((address) => {
    const opened = open(address);
    opened?.close();
    return opened !== null;
  }),
  share: () => navigator.share({title: "title", url: location.href}),
  screen: () => navigator.mediaDevices.getDisplayMedia({video: true}),
  passkey: () => navigator.credentials.get({publicKey: {challenge: new Uint8Array(32), rpId: location.hostname}}),
  device: () => navigator.usb.requestDevice({filters: []}),
  port: () => navigator.serial.requestPort(),
  color: () => new EyeDropper().open(),
  cast: () => new PresentationRequest([`${location.origin}/cast`]).start(),
  wallet: () => navigator.credentials.get({mediation: "required", digital: {requests: [
    {protocol: "openid4vp-v1-unsigned", data: {response_type: "vp_token", nonce: "none", dcql_query: {}}}]}}),
  notification: async () => {
    await Notification.requestPermission();
    const worker = await navigator.serviceWorker.register("/worker.js");
    await navigator.serviceWorker.ready;
    await worker.showNotification("title", {tag: "one"});
    await pause(2000);
    const there = await worker.getNotifications();
    there.forEach((one) => one.close());
    await pause(500);
    return [there.length, (await worker.getNotifications()).length];
  },
  person: async () => {
    await IdleDetector.requestPermission();
    const detector = new IdleDetector();
    await detector.start({threshold: 60000});
    return [detector.userState, detector.screenState];
  },
};
addEventListener("click", async (event) => {
  const name = window.step;
  if (!event.isTrusted || !name) return;
  window.step = null; heard = [];
  const start = performance.now();
  const end = await (async () => steps[name]())().then((value) => value ?? null, (problem) => problem.name);
  const took = Math.round(performance.now() - start);
  await pause(700);
  window.done[name] = {end, took, heard, focus: document.hasFocus()};
});
onload = () => fetch("/ready", {method: "POST", body: "{}"});
</script></body>"""
STEPS = ("print", "program", "stranger", "schemes", "share", "screen", "passkey", "device", "port", "color", "cast",
         "wallet", "notification", "person")
# Steps that begin with a question the API answers.
ASKED = ("notification", "person")
PRINTING = ["beforeprint", "print: true", "afterprint", "print: false"]
AWAY = ["blur", "focus"]
# Step -> how it ends and what the page hears of its window. A choice of screens to cast to that is given up tells the
# page whether the network has any (`MediaRouteStarter`).
EXPECTED = {"print": (None, PRINTING), "program": (None, AWAY), "stranger": (None, []), "share": ("AbortError", AWAY),
            "screen": ("NotAllowedError", AWAY), "passkey": ("NotAllowedError", AWAY),
            "device": ("NotFoundError", AWAY), "port": ("NotFoundError", AWAY), "color": ("AbortError", []),
            "wallet": ("NotAllowedError", AWAY),
            "cast": (("NotAllowedError", "NotFoundError"), AWAY)}
# The time a person takes to close a window (UnseenDialog::TimeToClose), with a slow computer's delay.
SHORTEST, LONGEST = 1300, 9000
TIMED = ("print", "share", "screen", "passkey", "device", "port", "color", "cast", "wallet")


def take(host: Host, page: str, step: str) -> dict:
    """One click for a step: what the page tells of it, and the windows the desktop showed meanwhile."""
    def evaluate(text: str):
        ask = {"profile": PROFILE, "page": page, "expression": text, "world": "main"}
        return host.call("script.evaluate", ask, timeout=30)["value"]

    evaluate(f"window.step = {json.dumps(step)}")
    click = {"action": "click", "x": 300, "y": 300, "button": "left", "click_count": 1}
    host.call("input.mouse", {"profile": PROFILE, "page": page, "event": click})
    if step in ASKED:
        host.wait_event("dialog.opened", 20)
        host.call("dialogs.answer", {"profile": PROFILE, "page": page, "accept": True})
    shown, asked, told, late = [], time.monotonic(), None, False
    while told is None and time.monotonic() < asked + 20:
        time.sleep(0.4)
        shown += on_screen(host)
        told = evaluate(f"window.done[{json.dumps(step)}] ?? null")
        if told is None and not late and time.monotonic() > asked + LONGEST / 1000:
            late = True
            host.tell_stall(step)
    return {**(told or {"end": "nothing within 20 s"}), "shown": shown}


def run(exe: Path, route: Route) -> dict:
    site = Pages({"/": PAGE, "/worker.js": b"onfetch = null;"})
    host = Host(exe, work_folder("lb-unseen-"), route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        # A passkey needs a site with a name.
        host.open(PROFILE, model, host.profile_dir, [f"http://localhost:{site.server.server_port}/"],
                  restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        if not site.wait(1, 30):
            raise SystemExit("the page did not load")
        time.sleep(1)
        return {step: take(host, page, step) for step in STEPS}
    finally:
        host.stop()
        site.close()


def failures(seen: dict) -> list[str]:
    problems = []
    for step, (end, heard) in EXPECTED.items():
        got = seen[step]
        if got["end"] not in (end if isinstance(end, tuple) else (end,)) or got.get("heard") != heard:
            problems.append(f"{step}: ended with {got['end']}, heard {got.get('heard')}")
        if step in TIMED and not SHORTEST <= got.get("took", 0) <= LONGEST:
            problems.append(f"{step}: closed after {got.get('took')} ms")
    problems += [f"{step}: a window on the desktop" for step in STEPS if seen[step]["shown"]]
    problems += [f"{step}: the page stays without the focus" for step in STEPS if not seen[step].get("focus")]
    if seen["schemes"]["end"] != [False, True]:
        problems.append(f"schemes: Google Chrome's and Chromium's opened {seen['schemes']['end']}")
    if seen["notification"]["end"] != [1, 0]:
        problems.append(f"notification: there and closed {seen['notification']['end']}")
    if seen["person"]["end"] != ["active", "unlocked"]:
        problems.append(f"person: {seen['person']['end']}")
    return problems


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    route = Route()
    try:
        seen = run(args.exe or common.dev_exe(), route)
    finally:
        route.close()
    problems = failures(seen)
    (args.out / "unseen.json").write_text(json.dumps({"failures": problems, "seen": seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
