"""A profile moves from one service to another on this computer, each with its own data folder, and stays the same
browser (docs/reference/transfer.md): signed in, its site data in place, the same fingerprint. Sessions bound to a key of the
browser need HTTPS: `engine/build/continuity_check.py`.

Usage: python tools/bench/continuity.py --out <folder> --hidden <log> --lbd <lbd> --engine-exe <chrome>
Writes `continuity.json`; exit code 1 when something was lost on the way.
"""

from __future__ import annotations

import json
import sys
import time
from pathlib import Path
from types import SimpleNamespace

import options
from browser import Browser
from sign_in import HINTS, SignIn

from luzarix_browser.errors import LuzarixError

FILL = """(async () => {
  localStorage.kept = 'yes';
  const base = await new Promise((done) => { const ask = indexedDB.open('kept', 1);
    ask.onupgradeneeded = () => ask.result.createObjectStore('box'); ask.onsuccess = () => done(ask.result); });
  await new Promise((done) => { const work = base.transaction('box', 'readwrite');
    work.objectStore('box').put('yes', 'kept'); work.oncomplete = done; });
  await (await caches.open('kept')).put('/kept', new Response('yes'));
  const handle = await (await navigator.storage.getDirectory()).getFileHandle('kept', {create: true});
  const file = await handle.createWritable();
  await file.write('yes'); await file.close();
  await navigator.serviceWorker.register('/worker.js'); await navigator.serviceWorker.ready;
})()"""
READ = """(async () => {
  const base = await new Promise((done) => { const ask = indexedDB.open('kept', 1);
    ask.onsuccess = () => done(ask.result); ask.onupgradeneeded = () => ask.transaction.abort();
    ask.onerror = () => done(null); });
  const box = base && await new Promise((done) => { const ask = base.transaction('box').objectStore('box').get('kept');
    ask.onsuccess = () => done(ask.result); });
  const kept = await caches.match('/kept');
  const folder = await navigator.storage.getDirectory();
  const file = await folder.getFileHandle('kept').then((found) => found.getFile()).catch(() => null);
  return {local: localStorage.kept, box, cache: kept && await kept.text(), file: file && await file.text(),
    worker: (await navigator.serviceWorker.getRegistrations()).length};
})()"""
LOOKS = """(async () => {
  const hash = async (data) => [...new Uint8Array(await crypto.subtle.digest('SHA-256', data))].slice(0, 8).join('.');
  const canvas = document.createElement('canvas'), pen = canvas.getContext('2d');
  pen.font = '18px Arial'; pen.fillText('Same browser? \\u{1F600}', 4, 30); pen.arc(120, 60, 30, 0, 5); pen.stroke();
  const gl = document.createElement('canvas').getContext('webgl'), names = gl.getExtension('WEBGL_debug_renderer_info');
  const audio = new OfflineAudioContext(1, 4096, 44100);
  const tone = audio.createOscillator(), press = audio.createDynamicsCompressor();
  tone.type = 'triangle'; tone.connect(press); press.connect(audio.destination); tone.start();
  const wide = (name) => { pen.font = `40px "${name}", monospace`; return pen.measureText('mmmwwwlli').width; };
  const {languages, userAgent, hardwareConcurrency, deviceMemory} = navigator;
  return {userAgent, languages: languages.join(), hardwareConcurrency, deviceMemory,
    hints: JSON.stringify(await navigator.userAgentData.getHighEntropyValues(
      ['platformVersion', 'architecture', 'fullVersionList'])),
    screen: [screen.width, screen.height, screen.availHeight, screen.colorDepth, devicePixelRatio].join(),
    zone: Intl.DateTimeFormat().resolvedOptions().timeZone, card: gl.getParameter(names.UNMASKED_RENDERER_WEBGL),
    limits: [gl.MAX_TEXTURE_SIZE, gl.MAX_VARYING_VECTORS].map((name) => gl.getParameter(name)).join(),
    canvas: await hash(new TextEncoder().encode(canvas.toDataURL())),
    audio: await hash((await audio.startRendering()).getChannelData(0)),
    fonts: ['Calibri', 'Segoe UI', 'Bahnschrift', 'Agency FB', 'Garamond', 'Helvetica Neue'].map(wide).join()};
})()"""
SECONDS = 5   # docs/development/performance.md, Profile transfer
SIGNED_IN = {"lasting": True, "session": True, "hints": list(HINTS)}
KEPT = {"local": "yes", "box": "yes", "cache": "yes", "file": "yes", "worker": 1}
WANTED = {"before": {"account": SIGNED_IN, "storage": KEPT}, "after": {"account": SIGNED_IN, "storage": KEPT},
          "looks that differ": {}, "continuity": [], "sender starts again": "invalid_state", "moved in time": True}


def look(browser: Browser, profile: str, site: SignIn) -> tuple[dict, dict]:
    """What the site and its page find."""
    browser.call("pages.navigate", profile=profile, url=site.url("/account"), timeout_ms=30_000)
    account = json.loads(browser.evaluate(profile, "document.querySelector('pre').textContent"))
    return {"account": account, "storage": browser.evaluate(profile, READ)}, browser.evaluate(profile, LOOKS)


def signed_in(sender: Browser, site: SignIn) -> tuple[str, dict, dict]:
    profile = sender.create("continuity")
    sender.start(profile)
    sender.call("pages.navigate", profile=profile, url=site.url("/sign-in"), timeout_ms=30_000)
    sender.evaluate(profile, FILL)
    found, looks = look(sender, profile, site)
    sender.stop(profile)
    return profile, found, looks


def handed_over(sender: Browser, receiver: Browser, profile: str, file: Path) -> tuple[str, float]:
    """The profile's id at the recipient's and the seconds the export and the import took."""
    file.unlink(missing_ok=True)
    code = receiver.call("transfer.identity")["recipient_code"]
    begun = time.monotonic()
    sender.call("profiles.export", profiles=[profile], to=str(file), mode="move", protect={"recipients": [code]})
    moved = receiver.call("profiles.import", path=str(file))["profiles"][0]["id"]
    return moved, time.monotonic() - begun


def starts_again(sender: Browser, profile: str) -> str:
    try:
        sender.start(profile)
    except LuzarixError as refusal:
        return getattr(refusal, "kind", str(refusal))
    return "started"


def continuity(receiver: Browser, profile: str, seconds: float = 30) -> list | None:
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        report = receiver.call("profiles.get", profile=profile).get("continuity")
        if report:
            return report["differences"]
        time.sleep(0.2)
    return None


def side(settings: SimpleNamespace, name: str) -> Browser:
    folder = settings.out / name
    folder.mkdir(parents=True, exist_ok=True)
    return Browser(SimpleNamespace(**{**vars(settings), "out": folder, "data_dir": settings.data_dir / name,
                                      "pipe": f"{settings.pipe}-{name}"}))


def run(settings: SimpleNamespace) -> dict:
    with SignIn() as site, side(settings, "from") as sender, side(settings, "to") as receiver:
        profile, before, looks = signed_in(sender, site)
        moved, seconds = handed_over(sender, receiver, profile, settings.out / "moved.lbprofile")
        receiver.start(moved)
        after, looks_after = look(receiver, moved, site)
        return {"before": before, "after": after,
                "looks that differ": {name: [value, looks_after.get(name)] for name, value in looks.items()
                                      if value != looks_after.get(name)},
                "continuity": continuity(receiver, moved), "sender starts again": starts_again(sender, profile),
                "moved in time": seconds <= SECONDS, "seconds": round(seconds, 1),
                "file_mb": round((settings.out / "moved.lbprofile").stat().st_size / 2**20, 2)}


def main() -> int:
    settings = options.read(__file__, __doc__)
    seen = run(settings)
    lost = [name for name, wanted in WANTED.items() if seen[name] != wanted]
    text = json.dumps({"seen": seen, "lost": lost}, indent=1)
    (settings.out / "continuity.json").write_text(text, encoding="utf-8", newline="\n")
    print(json.dumps(seen, indent=1))
    print("lost on the way:" if lost else "the same browser on the other side", ", ".join(lost))
    return 1 if lost else 0


if __name__ == "__main__":
    sys.exit(main())
