"""The browser's own pages (`chrome://version`, `chrome://extensions`, …): each one opens, and the engine lives on. The
profiles of a host share one browser process, so a page that ends it takes every open profile with it. Chromium holds
some pages to what a build is (`CHECK`s on the release channel, on Google's branding), and a patch elsewhere may break
such an agreement: 2026-12-27 the version page ended the engine, since it had become a stable release.

The engine itself names its pages (`chrome://chrome-urls`), the ones for debugging included. Those that end or hang a
browser on purpose are no links there and stay out. After a page that ended the engine the check goes on with another.

And the pages that list profiles know the context's alone: the host's own start profile, a guest or a profile made in
the browser have no device model, so a site in a window of theirs would see the real computer.

Words typed into the address bar go to Google and a new tab is Chrome's own, as in a fresh Chrome: ungoogled-chromium
has no search engine there and an empty page. And every page stops loading, the ones behind other tabs too: a question
of the page that the browser drops without an answer leaves it loading for ever. A page that only comes late is no
failure (`late_page.py`); the report says how late and what it waited for.

Usage: python engine/build/own_pages_check.py --out <folder> [--exe <chrome.exe>] [--only <url> ...]
"""

from __future__ import annotations

import argparse
import json
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import common
import late_page
from lbc_host import EngineError, Host, Route
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b332"
LIST = "chrome://chrome-urls/"
# Seconds until a page counts as late, how many more it gets then, and those until the engine counts as gone.
LOADED, MORE, GONE = 10, 30, 20
# The time a page has to stop loading after its `load`; what it starts afterwards begins within the second one.
SETTLED, AFTER_LOAD = 5, 0.8
ENDLESS = "it never stops loading"
TOGETHER = 6
# An engine that names fewer pages than this has not shown its list.
FEWEST = 60
# No pages for a tab: Google Chrome 159.0.8154.113 shows an error there too, or a page that never loads.
NOT_FOR_A_TAB = {
    "chrome://app-settings/", "chrome://chrome-signin/", "chrome://constrained-test/", "chrome://dino/",
    "chrome://internals/", "chrome://signin-error/", "chrome-untrusted://glic/", "chrome-untrusted://print/",
    "chrome-untrusted://read-anything-side-panel.top-chrome/",
    # Google's search with its AI there, and nothing without Google's services.
    "chrome://contextual-tasks/",
}
# This one ends Google Chrome as well: a page of a dialog that expects its dialog.
ENDS_CHROME = "chrome://history-sync-optin/"
# The debugging pages are off until somebody presses the button of the list.
SHOWN = """(async () => {
  const wait = (test) => new Promise((done) => {
    const look = () => test() ? done(test()) : setTimeout(look, 50);
    look();
  });
  const root = (await wait(() => document.querySelector("chrome-urls-app")?.shadowRoot));
  const links = () => [...root.querySelectorAll("a")].map((link) => link.href);
  await wait(() => links().length);
  root.querySelector("cr-button, button")?.click();
  await new Promise((done) => setTimeout(done, 500));
  return [...new Set(links())].filter((url) => /^chrome(-untrusted)?:/.test(url));
})()"""

# The folder inside a context's `user_data` that Chrome's profile is.
PROFILE_FOLDER = "Default"
PROFILES = """(async () => {
  while (!document.querySelector("profile-internals-app")?.profilesList_?.length) {
    await new Promise((done) => setTimeout(done, 50));
  }
  return document.querySelector("profile-internals-app").profilesList_.map((one) => one.profileState.profilePath);
})()"""
OFFERS = """(async () => {
  const {loadTimeData} = await import("chrome://resources/js/load_time_data.js");
  return ["isGuestModeEnabled", "isProfileCreationAllowed"].filter((name) => loadTimeData.getBoolean(name));
})()"""

# Chrome's search engine and its new tab.
SEARCH = "https://www.google.com/search?q=%s"
NEW_TAB = "chrome://new-tab-page/"
# The browser leaves the question without an answer while it still loads its list of engines.
SEARCHES = """(async () => {
  const {sendWithPromise} = await import("chrome://resources/js/cr.js");
  const soon = () => new Promise((done) => setTimeout(done, 300));
  let engines;
  while (!engines) {
    engines = await Promise.race([sendWithPromise("getSearchEnginesList"), soon()]);
  }
  return engines.defaults.filter((one) => one.default).map((one) => one.url).join(" ");
})()"""


class Browser:
    """An engine with one profile that is started again whenever a page has ended it."""

    def __init__(self, exe: Path, route: Route):
        self.exe, self.route, self.host = exe, route, None
        self.late: dict[str, dict] = {}

    def start(self) -> None:
        self.host = Host(self.exe, work_folder("lb-own-pages-") / "host", route=self.route)
        self.host.start()
        self.host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), self.host.profile_dir, ["about:blank"],
                       restore_session=False)

    def stop(self) -> None:
        if self.host is not None:
            self.host.stop()
            self.host = None

    def ask(self, method: str, **params):
        return self.host.call(method, {"profile": PROFILE, **params}, timeout=GONE)

    def lives(self) -> bool:
        """Whether the engine still answers; it is given the moment its end takes."""
        time.sleep(0.2)
        try:
            self.ask("pages.list")
            return True
        except (EngineError, TimeoutError, OSError):
            return False

    def opened(self, url: str) -> tuple[str | None, str | None]:
        """Opens `url` in a tab of its own: the tab, or what went wrong."""
        try:
            return self.ask("pages.open", url=url, wait="load", timeout_ms=LOADED * 1000)["id"], None
        except (EngineError, TimeoutError, OSError) as error:
            if isinstance(error, EngineError) and error.kind == "timeout" and url not in NOT_FOR_A_TAB:
                return self.looked_after(url)
            return None, str(error)

    def looked_after(self, url: str) -> tuple[str | None, str | None]:
        """The tab of a page that missed its time, and what is wrong with it if it does not load later either."""
        try:
            late = late_page.look_after(self.ask, url, LOADED, MORE)
        except (EngineError, TimeoutError, OSError) as error:
            late = late_page.Late(f"it did not load in time and does not answer: {error}")
        if late.problem:
            self.host.tell_stall(url)
        self.late[url] = {"seconds": late.seconds, "state": late.state}
        return late.tab, late.problem

    def still_loading(self, pages: list[str]) -> set[str]:
        """Which of the tabs show the sign of a page that loads for good: some go on after their `load`."""
        end = time.monotonic() + SETTLED
        time.sleep(AFTER_LOAD)
        while loading := {one["id"] for one in self.ask("pages.list")["pages"] if one["loading"]} & set(pages):
            if time.monotonic() > end:
                return loading
            time.sleep(0.2)
        return set()

    def opened_and_closed(self, urls: list[str]) -> dict[str, str | None]:
        """What went wrong with each of `urls`, opened together."""
        with ThreadPoolExecutor(len(urls)) as together:
            tabs = dict(zip(urls, together.map(self.opened, urls)))
        try:
            loading = self.still_loading([page for page, _ in tabs.values() if page])
            for page, _ in tabs.values():
                if page:
                    self.ask("pages.close", page=page)
        except (EngineError, TimeoutError, OSError) as error:
            return {url: problem or str(error) for url, (_, problem) in tabs.items()}
        return {url: problem or (ENDLESS if page in loading else None) for url, (page, problem) in tabs.items()}

    def visit(self, urls: list[str]) -> dict[str, str]:
        """What went wrong with each of `urls`, opened together; one by one when the engine did not live through it."""
        if self.host is None:
            self.start()
        problems = self.opened_and_closed(urls)
        if self.lives():
            return {url: problem for url, problem in problems.items() if problem}
        self.stop()
        if len(urls) == 1:
            return {urls[0]: "the engine is gone"}
        return {url: problem for one in urls for url, problem in self.visit([one]).items()}

    def read(self, url: str, expression: str):
        """What `expression` gives on the page `url`."""
        page = self.ask("pages.open", url=url, wait="load")["id"]
        answer = self.ask("script.evaluate", page=page, expression=expression, world="main", await_promise=True)
        self.ask("pages.close", page=page)
        return answer.get("value")

    def own_pages(self) -> tuple[list[str], list[str]]:
        """The pages the engine names, and the profiles it knows or offers besides the context's."""
        self.start()
        urls = self.read(LIST, SHOWN)
        listed = self.read("chrome://profile-internals/", PROFILES)
        return urls, besides(listed, self.host.profile_dir) + self.read("chrome://profile-picker/", OFFERS)

    def search(self) -> list[str]:
        """What a search from the address bar and a new tab have that Chrome's do not."""
        engine = self.read("chrome://settings/search", SEARCHES)
        new_tab = self.read("chrome://newtab/", "location.href")
        wrong = [] if engine.startswith(SEARCH) else [f"the address bar searches with {engine or 'nothing'}"]
        return wrong + ([] if new_tab == NEW_TAB else [f"a new tab is {new_tab}"])


def besides(listed: list[str], user_data: Path) -> list[str]:
    """What the engine's register of profiles, `listed`, has wrong for one open context with this `user_data`."""
    others = [path for path in listed if Path(path) != user_data / PROFILE_FOLDER]
    return others if len(listed) > len(others) else ["the context's profile is missing", *others]


def failures(urls: list[str], problems: dict[str, str], others: list[str], search: list[str],
             every: bool = True) -> list[str]:
    few = [f"the engine names {len(urls)} pages only"] if every and len(urls) < FEWEST else []
    profiles = [f"profiles besides the context's: {', '.join(others)}"] if others else []
    pages = [f"{url}: {problem}" for url, problem in problems.items() if url not in NOT_FOR_A_TAB]
    return few + profiles + search + pages


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--only", nargs="*", help="these pages, instead of all the engine names")
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    route = Route()
    browser = Browser(args.exe or common.dev_exe(), route)
    problems = {}
    try:
        urls, others = (args.only, []) if args.only else browser.own_pages()
        search = [] if args.only else browser.search()
        wanted = [url for url in urls if url != ENDS_CHROME]
        for first in range(0, len(wanted), TOGETHER):
            problems |= browser.visit(wanted[first:first + TOGETHER])
    finally:
        browser.stop()
        route.close()
    found = failures(urls, problems, others, search, args.only is None)
    report = {"failures": found, "pages": urls, "problems": problems, "late": browser.late}
    (args.out / "own_pages.json").write_text(json.dumps(report, indent=1), encoding="utf-8")
    print("\n".join([*found, *(f"late: {url} {told}" for url, told in browser.late.items())]))
    print(f"{len(urls)} pages, {len(found)} failures, {len(browser.late)} late")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
