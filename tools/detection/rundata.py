"""What one run leaves in its folder: `<site>.txt` (one line per text run or line of the page) and `run.json` (which
browser, when, what became of each site). A run writes `run.json` after every site, so a run that stops half way still
says what it got. The report reads the same folder.
"""

from __future__ import annotations

import datetime
import json
from pathlib import Path

SCHEMA = "lb-detection/1"
RUN_FILE = "run.json"


class RunFolder:
    """The output folder of one run (`kind`: "engine" or "control")."""

    def __init__(self, folder: Path, kind: str, **meta):
        self.folder = folder
        folder.mkdir(parents=True, exist_ok=True)
        self.data = {"schema": SCHEMA, "kind": kind, "started": now(), "sites": {}, **meta}
        self.save()

    def set_meta(self, **meta) -> None:
        self.data.update(meta)
        self.save()

    def site_ok(self, name: str, lines: list[str], seconds: float, **extra) -> None:
        (self.folder / f"{name}.txt").write_text("\n".join(lines), encoding="utf-8", newline="\n")
        self.data["sites"][name] = {"status": "ok", "lines": len(lines), "seconds": round(seconds, 1), **extra}
        self.save()

    def site_failed(self, name: str, error: object) -> None:
        self.data["sites"][name] = {"status": f"failed: {str(error)[:200]}"}
        self.save()

    def save(self) -> None:
        (self.folder / RUN_FILE).write_text(dumps(self.data), encoding="utf-8", newline="\n")


def dumps(data: object) -> str:
    return json.dumps(data, indent=1, ensure_ascii=False) + "\n"


def now() -> str:
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def load_run(folder: Path) -> dict:
    """`run.json` of a run folder; a folder without one (page texts only) counts every `.txt` as an ok site."""
    path = folder / RUN_FILE
    if path.exists():
        return json.loads(path.read_text(encoding="utf-8"))
    sites = {file.stem: {"status": "ok"} for file in sorted(folder.glob("*.txt"))}
    return {"schema": SCHEMA, "kind": "unknown", "sites": sites}


def site_status(run: dict, folder: Path, name: str) -> str:
    """"ok" when the site's text was saved and holds something; else why not."""
    info = run.get("sites", {}).get(name)
    if info is None:
        return "missing"
    if info["status"] != "ok":
        return info["status"]
    path = folder / f"{name}.txt"
    if not path.exists():
        return "failed: no page text"
    return "ok" if path.stat().st_size > 0 else "failed: empty page text"
