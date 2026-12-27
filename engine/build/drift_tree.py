"""Single files and folder listings of any Chromium version: a comparison of two versions (`drift_sources.py`) needs a
few hundred files of each, not two trees. Files come from Chromium's own mirror on GitHub, which answers many requests,
listings and whole folders from its repository. V8, ANGLE and Dawn live in repositories of their own; the version's
`DEPS` names their revision. Everything read is kept under the work root, as a tag never changes.
"""

from __future__ import annotations

import io
import json
import re
import tarfile
import time
import urllib.error
import urllib.request
from collections.abc import Iterable
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

REPOSITORY = "https://chromium.googlesource.com/chromium/src"
MIRROR = "https://raw.githubusercontent.com"
# Folder in the tree → repository on GitHub and the variable of `DEPS` that holds its revision.
PARTS = {"v8/": ("v8/v8", "v8_revision"),
         "third_party/angle/": ("google/angle", "angle_revision"),
         "third_party/dawn/": ("google/dawn", "dawn_revision")}
TRIES = 5
AT_ONCE = 8


def download(url: str) -> bytes | None:
    """The body at `url`; None when there is nothing there. A busy server is asked again."""
    for attempt in range(TRIES):
        try:
            with urllib.request.urlopen(url, timeout=120) as response:
                return response.read()
        except urllib.error.HTTPError as error:
            if error.code == 404:
                return None
            if attempt == TRIES - 1:
                raise
        except (urllib.error.URLError, TimeoutError, ConnectionError):
            if attempt == TRIES - 1:
                raise
        time.sleep(4 * 2 ** attempt)
    return None


class Tree:
    """The files of one Chromium version."""

    def __init__(self, version: str, cache: Path):
        self.version = version
        self.cache = cache / version
        self.revisions: dict[str, str] = {}

    def text(self, path: str) -> str | None:
        """One file; None when the version has none of this name."""
        kept = self.cache / "files" / path
        gone = kept.with_name(kept.name + ".absent")
        if kept.exists():
            return kept.read_text(encoding="utf-8", errors="replace")
        if gone.exists():
            return None
        body = download(self.address(path))
        kept.parent.mkdir(parents=True, exist_ok=True)
        if body is None:
            gone.touch()
            return None
        data = body.replace(b"\r\n", b"\n")
        kept.write_bytes(data)
        return data.decode("utf-8", errors="replace")

    def texts(self, paths: Iterable[str]) -> dict[str, str | None]:
        """Several files at once."""
        wanted = sorted(set(paths))
        if self.text("chrome/VERSION") is None:   # else every file would seem to be gone
            raise ValueError(f"the mirror has no Chromium {self.version} yet")
        self.revision("v8/")   # reads DEPS once, before the threads ask for it
        with ThreadPoolExecutor(AT_ONCE) as pool:
            return dict(zip(wanted, pool.map(self.text, wanted)))

    def listing(self, folder: str) -> dict[str, str]:
        """Every file below `folder` (path → the id of its content); empty when the version has no such folder."""
        kept = self.cache / "folders" / (folder.strip("/").replace("/", "+") + ".json")
        if not kept.exists():
            body = download(f"{REPOSITORY}/+/refs/tags/{self.version}/{folder.strip('/')}/?format=JSON&recursive=1")
            entries = json.loads(body.partition(b"\n")[2])["entries"] if body else []
            kept.parent.mkdir(parents=True, exist_ok=True)
            kept.write_text(json.dumps({f"{folder.rstrip('/')}/{entry['name']}": entry["id"] for entry in entries
                                        if entry["type"] == "blob"}), encoding="utf-8")
        return json.loads(kept.read_text(encoding="utf-8"))

    def folder(self, folder: str, suffix: str) -> dict[str, str]:
        """Every file below `folder` whose name ends in `suffix`, with its text: the folder comes as one archive."""
        kept = self.cache / "archives" / f"{folder.strip('/').replace('/', '+')}{suffix}.json"
        if not kept.exists():
            archive = download(f"{REPOSITORY}/+archive/refs/tags/{self.version}/{folder.strip('/')}.tar.gz")
            texts = {}
            with tarfile.open(fileobj=io.BytesIO(archive or b""), mode="r:gz") as files:
                for entry in files:
                    if entry.isfile() and entry.name.endswith(suffix):
                        body = files.extractfile(entry)
                        texts[f"{folder.strip('/')}/{entry.name}"] = body.read().decode("utf-8", errors="replace")
            kept.parent.mkdir(parents=True, exist_ok=True)
            kept.write_text(json.dumps(texts), encoding="utf-8")
        return json.loads(kept.read_text(encoding="utf-8"))

    def address(self, path: str) -> str:
        for folder, (repository, _) in PARTS.items():
            if path.startswith(folder):
                return f"{MIRROR}/{repository}/{self.revision(folder)}/{path.removeprefix(folder)}"
        return f"{MIRROR}/chromium/chromium/{self.version}/{path}"

    def revision(self, folder: str) -> str:
        """The revision of a part of the tree that has its own repository."""
        if not self.revisions:
            deps = self.text("DEPS") or ""
            for part, (_, variable) in PARTS.items():
                found = re.search(rf"^\s*'{variable}':\s*'([0-9a-f]{{40}})'", deps, re.MULTILINE)
                if not found:
                    raise ValueError(f"DEPS of Chromium {self.version} names no {variable}")
                self.revisions[part] = found[1]
        return self.revisions[folder]
