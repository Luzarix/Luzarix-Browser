"""What lies between Chromium and our series, compared for a move (`drift_sources.py`):

- ungoogled-chromium's patches: one more of them, or another content, may take something from a page that every Google
  Chrome has. Only the removed and added lines count, as each new version moves the lines around them;
- the features Google switches on for every Chrome through its field trials, as `launches.h` lists them.
"""

from __future__ import annotations

import json
import zipfile
from pathlib import Path

from common import UNGOOGLED_URL, UNGOOGLED_WINDOWS_URL
from drift_code import BUILD_FILES, IGNORED
from drift_findings import FINGERPRINT, Finding
from drift_tree import download
from rebase_sparse import file_sections


def patches_of(repository: str, commit: str, cache: Path) -> dict[str, str]:
    """The patches of one commit's series, by name; `flags.gn` (the build arguments) goes with them."""
    kept = cache / "layers" / f"{repository.rsplit('/', 1)[1]}-{commit}.zip"
    if not kept.exists():
        body = download(f"{repository.removesuffix('.git')}/archive/{commit}.zip")
        if body is None:
            raise ValueError(f"{repository} has no commit {commit}")
        kept.parent.mkdir(parents=True, exist_ok=True)
        kept.write_bytes(body)
    with zipfile.ZipFile(kept) as archive:
        texts = {name.partition("/")[2]: name for name in archive.namelist()}

        def read(name: str) -> str:
            return archive.read(texts[name]).decode("utf-8", errors="replace").replace("\r\n", "\n")

        series = [line.split("#")[0].strip() for line in read("patches/series").splitlines()]
        found = {name: read(f"patches/{name}") for name in series if name}
        return {**found, "flags.gn": read("flags.gn")} if "flags.gn" in texts else found


def effect(patch: str, folders: tuple[str, ...]) -> list[str]:
    """The lines a patch removes and adds in files of these folders."""
    lines = []
    for path, section in sorted(file_sections(patch).items()):
        if path.startswith(folders) and not path.endswith(BUILD_FILES):
            lines += sorted(f"{path}: {line[0]} {line[1:].strip()}" for line in section.splitlines()[2:]
                            if line[:1] in ("-", "+") and not IGNORED.match(line[1:]))
    return lines


def ungoogled(old: dict, new: dict, cache: Path) -> list[Finding]:
    """A finding per patch that came, went or does something else where a page may tell."""
    settings = json.loads((FINGERPRINT / "watched.json").read_text(encoding="utf-8"))["layers"]
    findings = []
    for label, url in (("ungoogled", UNGOOGLED_URL), ("ungoogled_windows", UNGOOGLED_WINDOWS_URL)):
        if old[label] == new[label]:
            continue
        before, after = (patches_of(url, side[label], cache) for side in (old, new))
        for name in sorted(before.keys() | after.keys()):
            sides = [(text.splitlines() if name == "flags.gn" else effect(text, tuple(settings["folders"])))
                     for text in (before.get(name, ""), after.get(name, ""))]
            lines = [f"- {line}" for line in minus(*sides)] + [f"+ {line}" for line in minus(*reversed(sides))]
            if name not in after or name not in before:
                lines.insert(0, f"the patch is {'gone' if name not in after else 'new'}")
            if lines:
                findings.append(Finding(label, name, tuple(lines), settings["why"]))
    return findings


def minus(lines: list[str], others: list[str]) -> list[str]:
    left = list(others)
    kept = []
    for line in lines:
        if line in left:
            left.remove(line)
        else:
            kept.append(line)
    return kept


def launched(old: dict, new: dict) -> list[Finding]:
    """What Google's field trials switch now for every Chrome and did not before, or the other way round."""
    before, after = old.get("launches", []), new.get("launches", [])
    lines = [f"- {line}" for line in minus(before, after)] + [f"+ {line}" for line in minus(after, before)]
    return [Finding("launches", "field trials of every Chrome", tuple(lines),
                    "The features Google switched for every Chrome, as our engine carries them.")] if lines else []
