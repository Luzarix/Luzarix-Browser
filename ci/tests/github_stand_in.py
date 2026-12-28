"""A GitHub of the tests: the releases of one repository with their files, reached through the `gh` commands that the
release scripts use."""

from __future__ import annotations

import hashlib
import json
import subprocess
from pathlib import Path

REPOSITORY = "owner/lb"
real_run = subprocess.run


class GitHub:
    def __init__(self) -> None:
        self.releases: dict[str, dict] = {}
        self.latest = ""

    def add(self, tag: str, files: dict[str, bytes], draft: bool = False, **more: str) -> None:
        self.releases[tag] = {"draft": draft, "files": dict(files), **more}
        if not draft:
            self.latest = tag

    def file(self, tag: str, name: str) -> dict:
        return json.loads(self.releases[tag]["files"][name])

    def run(self, command: list[str], **options: object) -> subprocess.CompletedProcess:
        """Stands in for `subprocess.run`: other programs than `gh` run as they do."""
        if command[0] != "gh":
            return real_run(command, **options)
        try:
            return subprocess.CompletedProcess(command, 0, self.answer(*command[1:]), "")
        except KeyError as missing:
            return subprocess.CompletedProcess(command, 1, "", f"not found: {missing}")

    def answer(self, area: str, action: str, *rest: str) -> str:
        if area == "api":
            return self.latest if rest[-1] == ".tag_name" else json.dumps([[self.entry(tag) for tag in self.releases]])
        tag, options = rest[0], list(rest[1:])

        def value(name: str) -> str:
            return options[options.index(name) + 1]

        assert (area, value("--repo")) == ("release", REPOSITORY)
        if action == "create":
            files = [Path(one) for one in options[:options.index("--repo")]]
            self.add(tag, {path.name: path.read_bytes() for path in files}, draft="--draft" in options,
                     title=value("--title"), notes=Path(value("--notes-file")).read_text(encoding="utf-8"))
        elif action == "download":
            name = value("--pattern")
            (Path(value("--dir")) / name).write_bytes(self.releases[tag]["files"][name])
        elif action == "upload":
            assert "--clobber" in options
            self.releases[tag]["files"][Path(options[0]).name] = Path(options[0]).read_bytes()
        elif action == "delete":
            del self.releases[tag]
        else:
            assert action == "edit" and {"--draft=false", "--latest"} <= set(options)
            self.releases[tag]["draft"] = False
            self.latest = tag
        return ""

    def entry(self, tag: str) -> dict:
        release = self.releases[tag]
        place = f"https://github.com/{REPOSITORY}/releases/download/" + ("untagged-1" if release["draft"] else tag)
        return {"tag_name": tag, "draft": release["draft"], "assets": [
            {"name": name, "size": len(content), "state": "uploaded", "browser_download_url": f"{place}/{name}",
             "digest": f"sha256:{hashlib.sha256(content).hexdigest()}"} for name, content in release["files"].items()]}
