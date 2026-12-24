"""Extensions of an open profile over `lbc/1` (WU-B6-03): `extensions.install`, `list`, `update`, `remove`, the state
and the changes of `contexts.open`, `extensions.changed`.

Pass: the sample extension (`engine/tests/extensions/sample`) installs into an open profile, runs in pages and sees
what an installed extension sees in Chrome (`chrome.management` calls the installation a normal one, the names of
`chrome` are those of genuine Chrome, processors and memory are the model's); a page finds only the files the
extension shows to it; switched off, it is gone from pages; its state and its data survive a restart; a package given
while the profile was closed is there before the first tab; a broken package is refused; the pages that have
`chrome.runtime` or the store's API in genuine Chrome have it here (`engine/tests/extensions/chrome-names.json`).

Usage: python engine/build/extensions_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import base64
import json
import secrets
import shutil
import sys
import tempfile
import time
from pathlib import Path

import common
from cdp_check import Client
from context_check import PROFILE, Context
from engine_session import Pages
from lbc_host import Host, Route
from tracer_check import MODEL

TESTS = common.ENGINE / "tests" / "extensions"
ID = "fnfplligfiblnleafkmcnaofbmgjolgg"
# The public key whose digest is the id; nobody keeps the private half.
KEY = ("MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAwdDK7v3zQGCnEAkyf0DUQRQpjdz1a+HnD3yVOrcdFK1HFUU8+o5vIhroJrKN+u8RSLYr"
       "qZBE4b6RhQF2enIFOFNv2EmS4mW4BhQxk3JfFM8d91yAwt+f+hbbYSc3IdIW7vSIRva9C4ihLof+G4MWXk2bJbijsZBlEWvvmEORId/cqwnK4POf"
       "UPASNwkjFEJ4naw5L7tfIpzILgNCGMqhA4VIcVfNpAAkGjj09uj+kLf42d7LQUyEEOpieh1GGVLURxLCrmMNnHWSp3GJOKjXGlN7Bn9caTYOmgvI"
       "xB/LV7caxY3fFVwGulymNU6vQq7JytHFh2sLvCAePbWnIhax0wIDAQAB")
FOREIGN = "a" * 32
PAGE = b"""<!doctype html><meta charset="utf-8"><title>page</title><script>
const found = (url) => fetch(url).then((answer) => answer.status, (error) => String(error));
async function look(id) {
  const root = document.documentElement;
  for (let left = 50; root.dataset.extension && !root.dataset.report && left; left -= 1) {
    await new Promise((done) => setTimeout(done, 100));
  }
  const files = {};
  for (const name of ["seen.txt", "hidden.txt", "manifest.json"]) {
    files[name] = await found(`chrome-extension://${id}/${name}`);
  }
  window.seen = JSON.stringify({runs: root.dataset.extension ?? null, report: JSON.parse(root.dataset.report ?? "null"),
    names: Object.getOwnPropertyNames(chrome).sort(), files});
}
</script>"""


class Profile:
    """The check's one profile: its folder and key stay, engines come and go. `arguments`: more of the engine's."""

    def __init__(self, exe: Path, route: Route, site: str, arguments: list[str] | None = None):
        self.exe, self.route, self.site = exe, route, site
        self.arguments = ["--luzarix-window=offscreen", *(arguments or [])]
        self.folder = Path(tempfile.mkdtemp(prefix="lb-extensions-")) / "user-data"
        self.key, self.model = secrets.token_bytes(32), json.loads(MODEL.read_text(encoding="utf-8"))
        self.host: Host | None = None

    def package(self, name: str = "sample") -> dict:
        """A copy of the sample where the service puts a package for the engine to take."""
        folder = self.folder / "Extension Packages" / name
        shutil.rmtree(folder, ignore_errors=True)
        shutil.copytree(TESTS / "sample", folder)
        return {"id": ID, "key": KEY, "folder": str(folder)}

    def start(self, **settings) -> Context:
        self.stop()
        self.host = Host(self.exe, Path(tempfile.mkdtemp(prefix="lb-extensions-host-")), self.arguments, route=self.route)
        self.host.start()
        self.host.open(PROFILE, self.model, self.folder, [f"{self.site}/"], restore_session=False, data_key=self.key,
                       settings={"extensions": [], **settings})
        return Context(self.host, self.host.wait_event("page.created", 30)["page"]["id"])

    def stop(self) -> None:
        if self.host:
            self.host.stop()
        self.host = None


def look(ctx: Context, site: str | None = None, extension: str = ID) -> dict:
    """What a page sees; without `site`: the tab as it stands."""
    if site:
        ctx.ask("pages.navigate", page=ctx.page, url=f"{site}/", wait="load")
    ready = f"typeof look === 'function' && document.readyState === 'complete' && (void look('{extension}'), true)"
    for _ in range(100):
        if ctx.value(ready):
            break
        time.sleep(0.1)
    for _ in range(100):
        if seen := ctx.value("window.seen ?? null"):
            return json.loads(seen)
        time.sleep(0.1)
    return {}


def change(ctx: Context, ids: list[str], method: str, **params) -> dict:
    """The answer of a call, and whether `extensions.changed` told that `ids` are on after it."""
    ctx.told += ctx.host.received()
    ctx.told.clear()
    answer = ctx.ask(method, **params)
    return {"answer": answer,
            "told": ctx.wait("extensions.changed", lambda event: event["enabled"] == ids, 10) is not None}


def names_on(client: Client, url: str) -> dict:
    """The names of `chrome` on a page of `url`, answered here: nothing is asked of the site."""
    target = client.command("Target.createTarget", url="about:blank")["result"]["targetId"]
    session = client.attach(target)
    client.command("Fetch.enable", session, patterns=[{"urlPattern": "*"}])
    client.command("Runtime.evaluate", session, expression=f"void (location.href = {json.dumps(url)})")

    def asked(event: dict) -> bool:
        message = json.loads(event["message"])
        return message.get("method") == "Fetch.requestPaused" and message.get("sessionId") == session
    paused = client.ctx.wait("cdp.message", asked, 20)
    if not paused:
        return {}
    client.command("Fetch.fulfillRequest", session, requestId=json.loads(paused["message"])["params"]["requestId"],
                   responseCode=200, responseHeaders=[{"name": "content-type", "value": "text/html"}],
                   body=base64.b64encode(b"<!doctype html><title>page</title>").decode())
    script = "document.title === 'page' ? JSON.stringify(Object.getOwnPropertyNames(chrome).sort()) : null"
    for _ in range(50):
        if names := client.value(session, script):
            client.command("Target.closeTarget", targetId=target)
            return json.loads(names)
        time.sleep(0.1)
    return {}


def play(profile: Profile) -> dict:
    site, reference = profile.site, common.read_json(TESTS / "chrome-names.json")
    ctx = profile.start()
    seen: dict = {"before": look(ctx), "none": ctx.ask("extensions.list")}
    client = Client(ctx, "sites")
    seen["sites"] = {url: names_on(client, url) for url in reference["sites"]}
    ctx.ask("cdp.close", connection="sites")
    seen["installed"] = change(ctx, [ID], "extensions.install", package=profile.package(), enable=True, pin=True)
    seen["on"], seen["foreign"] = look(ctx, site), look(ctx, site, FOREIGN)["files"]
    seen["off"] = change(ctx, [], "extensions.update", extension=ID, enabled=False, pinned=False)
    seen["page off"], seen["listed"] = look(ctx, site), ctx.ask("extensions.list")["extensions"]
    ctx = profile.start(extensions=[ID])
    seen["again"], seen["again listed"] = look(ctx), ctx.ask("extensions.list")["extensions"]
    ctx = profile.start(extensions=[])
    seen["not named"] = look(ctx)
    seen["removed"] = ctx.ask("extensions.remove", extension=ID)
    seen["after"], seen["twice"] = ctx.ask("extensions.list"), ctx.refused("extensions.remove", extension=ID)
    broken = profile.package("broken")
    (Path(broken["folder"]) / "manifest.json").write_text("{", encoding="utf-8")
    seen["broken"] = ctx.refused("extensions.install", package=broken, enable=True)
    ctx = profile.start(extensions=[ID], extension_changes={"install": [profile.package()], "pin": [ID]})
    seen["waiting"], seen["waiting listed"] = look(ctx), ctx.ask("extensions.list")["extensions"]
    return seen


def failures(seen: dict, reference: dict, model: dict) -> list[str]:
    def runs(page: dict) -> bool:
        return page.get("runs") == ID and bool(page.get("report"))

    def state(extension: dict) -> tuple:
        return extension.get("name"), extension.get("version"), extension.get("enabled"), extension.get("pinned")

    def one(listed: list) -> dict:
        return listed[0] if len(listed) == 1 else {}
    report = seen["on"].get("report") or {}
    own, files = report.get("self", {}), seen["on"].get("files", {})
    cores, memory = model["device"]["cpu"]["cores"], model["device"]["memory_gb"]
    checks = {
        "a new profile has no extension": seen["none"] == {"extensions": []} and seen["before"].get("runs") is None,
        "an installation is answered": state(seen["installed"]["answer"]) == ("Check of extensions", "1.2.3", True, True),
        "an installation is told": seen["installed"]["told"],
        "it runs in pages": runs(seen["on"]),
        "it is a normal installation": (own.get("installType"), own.get("enabled"), own.get("mayDisable"),
                                        "updateUrl" in own) == ("normal", True, True, False),
        "its worker has Chrome's APIs": report.get("names") == reference["worker"],
        "its content script has Chrome's APIs": report.get("content") == reference["content"],
        "it reads the model's computer": report.get("processors") == [cores, cores] and report.get("cores") == cores
        and memory - 1 < report.get("memory", 0) / 2**30 <= memory,
        "a page finds only what is shown": files.get("seen.txt") == 200
        and files.get("hidden.txt") == files.get("manifest.json") == seen["foreign"].get("hidden.txt") != 200,
        "a page's own names stay": seen["on"].get("names") == seen["before"].get("names") == reference["page"],
        "switched off": state(seen["off"]["answer"])[2:] == (False, False) and seen["off"]["told"]
        and one(seen["listed"]).get("enabled") is False,
        "switched off it is gone from pages": seen["page off"].get("runs") is None
        and seen["page off"].get("files") == seen["foreign"],
        "it is there after a restart": runs(seen["again"]) and one(seen["again listed"]).get("enabled") is True,
        "its data survive": seen["again"].get("report", {}).get("mark") == report.get("mark") is not None,
        "not named, it is off": seen["not named"].get("runs") is None,
        "removed": seen["removed"] == {} and seen["after"] == {"extensions": []} and seen["twice"] == "not_found",
        "a broken package is refused": seen["broken"] == "invalid_params",
        "a waiting package is there before the first tab": runs(seen["waiting"])
        and state(one(seen["waiting listed"]))[2:] == (True, True),
        **{f"names of chrome on {url}": seen["sites"][url] == names for url, names in reference["sites"].items()},
    }
    return [name for name, passed in checks.items() if not passed]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    pages, route = Pages({"/": PAGE}), Route()
    profile = Profile(args.exe or common.dev_exe(), route, pages.url(""))
    try:
        seen = play(profile)
    finally:
        profile.stop()
        route.close()
        pages.close()
    problems = failures(seen, common.read_json(TESTS / "chrome-names.json"), profile.model)
    (args.out / "extensions.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    print(*(f"FAIL {problem}" for problem in problems), f"{len(problems)} failures", sep="\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
