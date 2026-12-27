"""The language of a profile as Chrome has it on a computer set up in that language (WU-B2-23): the host starts with
the interface locale (`intl.app_locale`) the service gives it, the context with the languages.

Pass: `navigator.languages`, the default locale of `Intl` in a page and a worker, dates and numbers, the browser's own
words equal real Chrome's (`CHROME`, Chrome for Testing 159 started with
`--lang`).

Usage: python engine/build/locale_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route
from tracer_check import MODEL
from work_folder import work_folder

PROFILE = "00000000-0000-4000-8000-00000000b223"
PAGE = b"""<!doctype html><meta charset="utf-8"><title>locale</title><form><input required id="field"></form><script>
const formats = `(() => {
  const day = new Date(Date.UTC(2026, 0, 25, 12));
  return {intl: Intl.DateTimeFormat().resolvedOptions().locale, languages: navigator.languages.join(),
          language: navigator.language, number: (1234567.89).toLocaleString(),
          date: day.toLocaleDateString(undefined, {dateStyle: "full", timeZone: "UTC"})};
})()`;
const source = URL.createObjectURL(new Blob(["postMessage(" + formats + ")"]));
const inWorker = new Promise((done) => { new Worker(source).onmessage = (event) => done(event.data); });
const read = async () => ({page: eval(formats), worker: await inWorker,
                           words: document.getElementById("field").validationMessage});
</script>"""
# Interface locale -> what a page reads in Chrome.
CHROME = {
    "de": {"languages": "de-DE,de,en-US,en", "number": "1.234.567,89",
           "date": "Sonntag, 25. Januar 2026", "words": "Fülle dieses Feld aus."},
    "es-419": {"languages": "es-419,es", "number": "1,234,567.89",
           "date": "domingo, 25 de enero de 2026", "words": "Completa este campo"},
    "ja": {"languages": "ja,en-US,en", "number": "1,234,567.89",
           "date": "2026年1月25日日曜日", "words": "このフィールドを入力してください。"},
    "ru": {"languages": "ru-RU,ru,en-US,en", "number": "1\u00a0234\u00a0567,89",
           "date": "воскресенье, 25 января 2026 г.", "words": "Заполните это поле."},
}


def read(exe: Path, route: Route, locale: str) -> dict:
    """What the page reads in a context of `locale`."""
    site = Pages({"/": PAGE})
    work = work_folder("lb-locale-")
    state = {"intl": {"app_locale": locale}}
    host_dir = work / "host"
    host_dir.mkdir()
    (host_dir / "Local State").write_text(json.dumps(state), encoding="utf-8")
    host = Host(exe, host_dir, route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        model["languages"] = CHROME[locale]["languages"].split(",")
        host.open(PROFILE, model, work / "user-data", [site.url("/")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        host.wait_event("page.loaded", 30)
        ask = {"profile": PROFILE, "page": page, "expression": "read()", "world": "main"}
        return host.call("script.evaluate", ask, timeout=60)["value"]
    finally:
        host.stop()
        site.close()


def expected(locale: str) -> dict:
    """What `read()` gives in Chrome: a page and a worker agree."""
    values = dict(CHROME[locale])
    words = values.pop("words")
    formats = {"intl": locale, "language": values["languages"].split(",")[0], **values}
    return {"page": formats, "worker": dict(formats), "words": words}


def failures(seen: dict[str, dict]) -> list[str]:
    """Every part that is not Chrome's: `de: words`."""
    return [f"{locale}: {name}" for locale in CHROME for name, value in expected(locale).items()
            if seen.get(locale, {}).get(name) != value]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    route = Route()
    try:
        seen = {locale: read(args.exe or common.dev_exe(), route, locale) for locale in CHROME}
    finally:
        route.close()
    problems = failures(seen)
    report = json.dumps({"failures": problems, "seen": seen}, indent=1, ensure_ascii=False)
    (args.out / "locale.json").write_text(report, encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
