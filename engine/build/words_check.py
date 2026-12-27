"""What ungoogled-chromium takes out of Chromium and a page can tell, as Google Chrome 159 answers it: the addresses in
messages of errors and in reports (`site_names.py`), the sites that may play sound at once (Chrome's list of them,
`MEIPreload`), hyphenation (`hyphen-data`), lasting storage for the sites of the web apps Chrome comes with, a sign-in
through the browser that asks the service of the sign-in (FedCM), the names under which it masks addresses, looked up
for a page like any other. Last, the program itself: no sentence of `chrome.dll` may hold a masked address.

The engine runs as the service starts it, on a route that leads to this computer only (`local_gateway.py`), where the
sites answer under their names.

Usage: python engine/build/words_check.py --out <folder> [--exe <chrome.exe>] [--reference]
`--reference`: `--exe` is an ordinary Chrome, the check of the check itself (without the names asked for, which only the
route sees, and without hyphenation: a new profile of Chrome has not downloaded its dictionaries yet).
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

import common
from engine_session import Pages, end_processes
from lbc_host import Host
from local_gateway import LocalRoute
from reporting_check import certificate
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b30b"
SITE, LISTED, SIGN_IN = "words.test", "www.youtube.com", "signin.test"
# The first is the visible tab: a page nobody has seen yet waits with its sound.
START_PAGES = [f"https://{LISTED}/", f"https://{SITE}/"]
SIGN_IN_PATH = "/.well-known/web-identity"
SECONDS = 60
PAGE = """<!doctype html><html lang="en"><meta charset="utf-8"><title>words</title><script type="module">
const said = async (action) => {
  try { await action(); return "done"; } catch (problem) { return `${problem.name}: ${problem.message}`; }
};
const sound = () => {  // a second of silence
  const rate = 8000, view = new DataView(new ArrayBuffer(44 + rate * 2));
  const text = (at, letters) => [...letters].forEach((c, i) => view.setUint8(at + i, c.charCodeAt(0)));
  text(0, "RIFF"); view.setUint32(4, 36 + rate * 2, true); text(8, "WAVEfmt "); view.setUint32(16, 16, true);
  view.setUint16(20, 1, true); view.setUint16(22, 1, true); view.setUint32(24, rate, true);
  view.setUint32(28, rate * 2, true); view.setUint16(32, 2, true); view.setUint16(34, 16, true);
  text(36, "data"); view.setUint32(40, rate * 2, true);
  return new Audio(URL.createObjectURL(new Blob([view.buffer], {type: "audio/wav"})));
};
const height = (lang, word, hyphens) => {
  const box = document.body.appendChild(document.createElement("div"));
  box.lang = lang; box.textContent = word; box.style.cssText = `width: 60px; hyphens: ${hyphens}`;
  const pixels = box.offsetHeight; box.remove(); return pixels;
};
const broken = (lang, word) => height(lang, word, "auto") > height(lang, word, "manual");
const reports = [];
new ReportingObserver((list) => reports.push(...list.map((r) => r.body.message))).observe();
const answers = {play: await said(() => sound().play()),
  interrupted: await said(() => { const a = sound(), started = a.play(); a.pause(); return started; })};
navigator.vibrate(5);
await new Promise((done) => setTimeout(done, 200));
answers.reports = reports;
answers.kept = await navigator.storage.persist();
if (location.hostname === "words.test") {
  answers.pay = await said(() => new PaymentRequest([{supportedMethods: "https://play.google.com/billing"}],
    {total: {label: "x", amount: {currency: "USD", value: "1"}}}).show());
  answers.hyphens = {en: broken("en", "incomprehensibilities"), de: broken("de", "Lebensversicherung"),
                     ru: broken("ru", "достопримечательность")};
  await said(() => fetch("https://page.qjz9zk/"));
  void said(() => navigator.credentials.get({identity: {providers: [
    {configURL: "https://signin.test/config.json", clientId: "1"}]}}));
}
// The browser reads its list and installs its apps some seconds after the start, and a page keeps what was true when
// it was opened.
const tries = Number(sessionStorage.tries ?? 0);
if (location.hostname !== "words.test" && !(answers.play === "done" && answers.kept) && tries < 15) {
  sessionStorage.tries = tries + 1;
  setTimeout(() => location.reload(), 2000);
} else {
  await fetch("/report", {method: "POST", body: JSON.stringify({[location.hostname]: answers})});
}
</script></html>""".encode("utf-8")
# Google Chrome 159.0.8154.113, 2026-12-26.
NO_GESTURE = ("NotAllowedError: play() failed because the user didn't interact with the document first. "
              "https://goo.gl/xX8pDD")
INTERRUPTED = "AbortError: The play() request was interrupted by a call to pause(). https://goo.gl/LdLk22"
NO_BILLING = ('NotSupportedError: The payment method "https://play.google.com/billing" is not supported. Payment method '
              "https://play.google.com/billing is only supported in Trusted Web Activity.")
VIBRATE = ("Blocked call to navigator.vibrate because user hasn't tapped on the frame or any embedded frame yet: "
           "https://www.chromestatus.com/feature/5644273861001216.")
MASK, MASKED_NAME = b"qjz9zk", "page.qjz9zk"
# The sites Chromium's messages send people to, as ungoogled-chromium masks them.
MASKED_SITES = re.compile(rb"(?:goo\.gle?|mestatus|developer\.ch40me|(?:issues|blog|dev)\.ch40m1um)\.qjz9zk")
# Written to the console only, next to an address of a service of Google's that stays masked.
KNOWN = (b"#SandboxExternalProtocolBlocked",)


def text_around(program: bytes, at: int) -> bytes:
    """The string of the program that holds the byte `at`."""
    start = max(program.rfind(end, max(0, at - 1000), at) for end in (b"\0", b"\n")) + 1
    ends = [end for end in (program.find(mark, at, at + 1000) for mark in (b"\0", b"\n")) if end >= 0]
    return program[max(start, at - 1000):min(ends, default=at + 1000)]


def masked_sentences(program: bytes) -> list[str]:
    """The sentences of the program that hold a masked address."""
    found, at = set(), program.find(MASK)
    while at >= 0:
        text = text_around(program, at)
        if b" " in text and MASKED_SITES.search(text) and not any(known in text for known in KNOWN):
            found.add(text.decode("latin-1"))
        at = program.find(MASK, at + len(MASK))
    return sorted(found)


def run_engine(exe: Path, work: Path, switch: str, pages: Pages) -> list[str]:
    """The names the engine asked for."""
    port = pages.server.server_port
    route = LocalRoute({name: {443: port} for name in (SITE, LISTED, SIGN_IN)})
    host = Host(exe, work / "host", args=["--luzarix-window=offscreen", switch], route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), host.profile_dir,
                  START_PAGES, restore_session=False)
        finish(pages)
        return route.names
    finally:
        host.stop()
        route.close()


def run_reference(exe: Path, work: Path, switch: str, pages: Pages) -> list[str]:
    rules = ",".join(f"MAP {name}:443 127.0.0.1:{pages.server.server_port}" for name in (SITE, LISTED, SIGN_IN))
    subprocess.Popen([str(exe), f"--user-data-dir={work}", "--no-first-run", "--no-default-browser-check", switch,
                      f"--host-resolver-rules={rules}", *START_PAGES],
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        finish(pages)
        return []
    finally:
        end_processes(work.name)


def asked_sign_in(pages: Pages) -> bool:
    return any(r["path"] == SIGN_IN_PATH and r["host"].startswith(SIGN_IN) for r in pages.requests)


def finish(pages: Pages) -> None:
    """Both pages reported, and the sign-in had its time."""
    pages.wait(2, SECONDS)
    for _ in range(20):
        if asked_sign_in(pages):
            return
        pages.wait(3, 0.5)


def judged(answers: dict, sign_in: bool, masked: list[str], names: list[str],
           reference: bool = False) -> dict[str, bool]:
    page, listed = answers.get(SITE, {}), answers.get(LISTED, {})
    checks = {"sound without a gesture is refused in Chrome's words": page.get("play") == NO_GESTURE,
              "a payment method is refused in Chrome's words": page.get("pay") == NO_BILLING,
              "a report has Chrome's words": VIBRATE in listed.get("reports", []),
              "a site of Chrome's list plays sound at once": listed.get("play") == "done",
              "an interrupted sound has Chrome's words": listed.get("interrupted") == INTERRUPTED,
              "only the site of an app Chrome comes with may keep its storage": (
                  (listed.get("kept"), page.get("kept")) == (True, False)),
              "a sign-in through the browser asks its service": sign_in}
    if not reference:
        checks["words are hyphenated"] = page.get("hyphens") == {"en": True, "de": True, "ru": True}
        checks["a masked name is looked up for a page, and for nobody else"] = (
            {name for name in names if name.endswith(MASK.decode())} == {MASKED_NAME})
        checks["no sentence of the program holds a masked address"] = masked == []
    return checks


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--reference", action="store_true", help="--exe is an ordinary Chrome")
    args = parser.parse_args(argv)
    exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    work = work_folder("lb-words-")
    tls, key = certificate(work)
    pages = Pages({"/": PAGE}, tls=tls)
    try:
        names = (run_reference if args.reference else run_engine)(
            exe, work, f"--ignore-certificate-errors-spki-list={key}", pages)
    finally:
        pages.close()
    answers = {site: said for report in pages.reports for site, said in report.items()}
    masked = [] if args.reference else masked_sentences((exe.parent / "chrome.dll").read_bytes())
    checks = judged(answers, asked_sign_in(pages), masked, names, args.reference)
    (args.out / "words.json").write_text(json.dumps({"checks": checks, "answers": answers, "masked": masked}, indent=1,
                                                    ensure_ascii=False), encoding="utf-8")
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
