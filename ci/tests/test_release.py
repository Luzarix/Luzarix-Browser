"""A release from its plan to the page: what installed programs find in `updates.json`, and what stops a release."""

from __future__ import annotations

import base64
import json
import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import changelog  # noqa: E402
import program_key  # noqa: E402
import program_version  # noqa: E402
import release  # noqa: E402
import release_files  # noqa: E402
from github_stand_in import REPOSITORY, GitHub  # noqa: E402

import ci_channel as channel  # noqa: E402
import ci_release as engine_release  # noqa: E402
from package import asset  # noqa: E402
from signing import sign, verify  # noqa: E402

SEED = bytes(range(32))
PUBLIC = engine_release.public_key_of(SEED)
OLD, NEW = "159.0.8154.113", "159.0.8154.150"
OWN = ("cli.zip", "portable.zip", "setup.exe")   # the ends of the names of the program's files
BASE = f"https://github.com/{REPOSITORY}/releases/download"
CHANGES = "# Changelog\n\n## Unreleased\n\n### New\n\n- Folders.\n\n## 0.1.0 - 2026-12-28\n\n### New\n\n- First version.\n"


def package(folder: Path, version: str, build: int = 1) -> Path:
    """The files of an engine build, as `package.py` leaves them."""
    folder.mkdir()
    assets = []
    for suffix, kind in (("", "engine"), ("-symbols", "symbols")):
        file = folder / f"{channel.package_name(version, build)}{suffix}.zip"
        file.write_bytes(f"{kind} {version}".encode())
        assets.append(asset(file, kind, "https://example.invalid/releases"))
    manifest = {"format": "lbe/1", "version": version, "build": build, "released_at": "2026-12-27T00:00:00Z",
                "min_service": "0.1.0", "assets": assets}
    (folder / f"engine-{version}-lb{build}.json").write_text(json.dumps(manifest), encoding="utf-8")
    return folder


@pytest.fixture
def github(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> GitHub:
    """A repository with version 0.1.0 out, whose engine was signed when its files lay in another release."""
    monkeypatch.setenv("LB_RELEASE_SEED", base64.b64encode(SEED).decode())
    monkeypatch.setenv("LB_RELEASE_PUBLIC_KEY", base64.b64encode(PUBLIC).decode())
    monkeypatch.setattr(program_key, "PUBLISHED", base64.b64encode(
        b"Ed" + bytes(8) + program_key.raw_public(program_key.update_key(SEED))).decode())
    log = tmp_path / "CHANGELOG.md"
    log.write_text(CHANGES, encoding="utf-8")
    monkeypatch.setattr(changelog, "FILE", log)
    monkeypatch.setattr(release, "PAUSE", 0)
    monkeypatch.setattr(release, "contains", lambda commit: commit == "c0de")
    made = package(tmp_path / "first", OLD)
    manifest = json.loads((made / f"engine-{OLD}-lb1.json").read_text(encoding="utf-8"))
    updates = {"version": "0.1.0", "platforms": {}, "engine": {
        "format": "lbe/1", "manifests": [sign({**manifest, "pace": "quick"}, SEED)], "source": {"inputs": "ab"}}}
    page = GitHub()
    page.add("engine-old", {"channel.json": b"{}"})
    page.add("v0.1.0", {"updates.json": json.dumps(updates).encode(),
                        **{file.name: file.read_bytes() for file in made.glob("*.zip")}})
    monkeypatch.setattr(subprocess, "run", page.run)
    return page


def run(command: str, *arguments: object) -> None:
    release.main([command, "--repository", REPOSITORY, *map(str, arguments)])


def note(folder: Path, version: str = NEW) -> Path:
    path = folder / "engine-checked.json"
    path.write_text(json.dumps({"package_run": "77", "commit": "c0de", "version": version, "inputs": "cd",
                                "pace": "careful"}), encoding="utf-8")
    return path


def make(folder: Path, version: str, *arguments: object) -> Path:
    """The files of the program and the release around them."""
    program = folder / f"program-{version}"
    program.mkdir()
    for name in OWN:
        (program / f"Luzarix-Browser-{version}-{name}").write_bytes(f"{name} {version}".encode())
    text = changelog.FILE.read_text(encoding="utf-8")
    changelog.FILE.write_text(changelog.released(text, version, "2026-12-29", NEW), encoding="utf-8")
    out = folder / f"release-{version}" / "files"
    run("make", "--version", version, "--program", program, "--out", out, *arguments)
    return out


def bring_out(folder: Path, version: str, *arguments: object) -> None:
    out = make(folder, version, *arguments)
    run("draft", "--version", version, "--folder", out, "--commit", "c0de")
    run("publish", "--version", version)


def test_a_version_with_another_engine_is_one_release_with_everything(tmp_path: Path, github: GitHub):
    bring_out(tmp_path, "0.1.1", "--engine", package(tmp_path / "engine", NEW), "--passed", note(tmp_path))
    out = github.releases["v0.1.1"]
    engine = channel.package_name(NEW, 1)
    assert sorted(out["files"]) == [*(f"Luzarix-Browser-0.1.1-{name}" for name in OWN), f"{engine}-symbols.zip",
                                    f"{engine}.zip", "updates.json"]
    assert (out["title"], out["draft"], github.latest) == ("Luzarix Browser 0.1.1", False, "v0.1.1")
    assert out["notes"].startswith("### New\n\n- Folders.\n\n### Improved\n\n- Updated to Chromium") and "|" not in out["notes"]
    updates = github.file("v0.1.1", "updates.json")
    program, archive = updates["platforms"]["windows-x86_64"], updates["platforms"]["windows-x86_64-portable"]
    assert (updates["version"], updates["notes"][:14]) == ("0.1.1", "New\n- Folders.")
    assert program["url"] == f"{BASE}/v0.1.1/Luzarix-Browser-0.1.1-setup.exe"
    assert archive["url"] == f"{BASE}/v0.1.1/Luzarix-Browser-0.1.1-portable.zip"
    for entry, content in ((program, b"setup.exe 0.1.1"), (archive, b"portable.zip 0.1.1")):
        assert program_key.signed_version(program_key.published_public(), entry["signature"], content) == "0.1.1"
    first, second = updates["engine"]["manifests"]
    assert (first["version"], first["pace"], second["version"], second["pace"]) == (NEW, "careful", OLD, "quick")
    assert first["released_at"] > "2026-12-28" and second["released_at"] == "2026-12-27T00:00:00Z"
    assert verify(first, PUBLIC) and verify(second, PUBLIC)
    assert first["assets"][0]["url"] == f"{BASE}/v0.1.1/{engine}.zip"
    assert second["assets"][0]["url"] == f"{BASE}/v0.1.0/{channel.package_name(OLD, 1)}.zip"
    assert updates["engine"]["source"] == {"commit": "c0de", "inputs": "cd"}


def test_an_engine_that_did_not_change_is_named_where_it_lies(tmp_path: Path, github: GitHub):
    bring_out(tmp_path, "0.1.1", "--engine", package(tmp_path / "engine", NEW), "--passed", note(tmp_path))
    engine_release.withdraw(REPOSITORY, OLD, 1, "Sites could tell it from Chrome.")
    before = github.file("v0.1.1", "updates.json")["engine"]
    assert before["withdrawn"][0]["version"] == OLD
    text = changelog.FILE.read_text(encoding="utf-8")
    changelog.FILE.write_text(text.replace("## Unreleased\n", "## Unreleased\n\n### Fixed\n\n- A crash.\n"), encoding="utf-8")
    bring_out(tmp_path, "0.1.2")
    assert sorted(github.releases["v0.1.2"]["files"]) == [*(f"Luzarix-Browser-0.1.2-{name}" for name in OWN),
                                                           "updates.json"]
    # The signed manifests as they were, and what was taken back stays taken back.
    assert github.file("v0.1.2", "updates.json")["engine"] == before


def test_a_rehearsal_leaves_no_trace(tmp_path: Path, github: GitHub, monkeypatch: pytest.MonkeyPatch):
    monkeypatch.delenv("LB_RELEASE_SEED")
    out = make(tmp_path, "0.1.1", "--rehearsal")
    assert not verify(json.loads((out / "updates.json").read_text(encoding="utf-8"))["engine"]["manifests"][0], PUBLIC)
    run("draft", "--version", "0.1.1", "--folder", out, "--commit", "c0de")
    assert github.releases["v0.1.1"]["draft"] and github.latest == "v0.1.0"
    run("drop", "--version", "0.1.1")
    run("drop", "--version", "0.1.0")
    assert sorted(github.releases) == ["engine-old", "v0.1.0"]


def test_a_draft_that_arrived_damaged_is_not_shown(tmp_path: Path, github: GitHub, monkeypatch: pytest.MonkeyPatch):
    out, whole = make(tmp_path, "0.1.1"), github.entry
    monkeypatch.setattr(github, "entry", lambda tag: {**whole(tag), "assets": whole(tag)["assets"][1:]})
    with pytest.raises(SystemExit, match="does not hold the files"):
        run("draft", "--version", "0.1.1", "--folder", out, "--commit", "c0de")


def test_a_wrong_key_signs_nothing(tmp_path: Path, github: GitHub, monkeypatch: pytest.MonkeyPatch):
    monkeypatch.setattr(program_key, "PUBLISHED", base64.b64encode(bytes(42)).decode())
    with pytest.raises(SystemExit, match="does not make the update key"):
        make(tmp_path, "0.1.1")


def test_what_an_installed_program_would_refuse_is_not_released(tmp_path: Path, github: GitHub):
    out = make(tmp_path, "0.1.1")
    keys, listed = release_files.release_keys(False), release.releases(REPOSITORY)

    def said(change) -> str:
        updates = json.loads((out / "updates.json").read_text(encoding="utf-8"))
        change(updates)
        (tmp_path / "changed").mkdir(exist_ok=True)
        (tmp_path / "changed" / "updates.json").write_text(json.dumps(updates), encoding="utf-8")
        for file in out.glob("Luzarix-Browser-*"):
            (tmp_path / "changed" / file.name).write_bytes(file.read_bytes())
        return "\n".join(release_files.problems(tmp_path / "changed", "0.1.1", f"{BASE}/v0.1.1", keys, listed))

    engine = {"version": OLD, "build": 1}
    assert said(lambda updates: None) == ""
    assert "does not announce" in said(lambda updates: updates.update(version="0.1.2"))
    assert "does not hold" in said(lambda updates: updates["engine"]["manifests"][0].update(pace="careful"))
    assert "taken back" in said(lambda updates: updates["engine"].update(withdrawn=[engine]))
    assert "is not at" in said(lambda updates: updates["engine"]["manifests"][0]["assets"][0].update(size=1))
    assert "required" in said(lambda updates: updates["engine"].pop("format"))


@pytest.mark.parametrize(("arguments", "reason"), [
    (["--version", "0.1.0"], "is not newer"),
    (["--version", "0.1"], "not a version"),
    (["--publish", "main", "--publishing", "false"], "switched off"),
    (["--publish", "main", "--publishing", "true"], "from the branch main"),
])
def test_a_plan_that_cannot_be_kept_ends_early(github: GitHub, monkeypatch, arguments, reason):
    monkeypatch.setenv("GITHUB_REF_NAME", "task")
    with pytest.raises(SystemExit, match=reason):
        run("plan", *arguments)


def test_the_plan_settles_the_next_version(tmp_path: Path, github: GitHub, monkeypatch, capsys):
    monkeypatch.setenv("GITHUB_OUTPUT", str(tmp_path / "output"))
    monkeypatch.setattr(program_version, "version", lambda: "0.1.0")
    run("plan", "--passed", note(tmp_path))
    assert (tmp_path / "output").read_text() == "version=0.1.1\npackage_run=77\n"
    assert "- Updated to Chromium" in capsys.readouterr().out
    assert (release.next_version("0.1.9", "0.2.0"), release.next_version(None, "0.1.0")) == ("0.2.0", "0.1.0")
    foreign = note(tmp_path)
    foreign.write_text(foreign.read_text().replace("c0de", "beef"))
    with pytest.raises(SystemExit, match="merge it first"):
        run("plan", "--passed", foreign)


def test_a_latest_release_without_its_updates_stops_everything(github: GitHub):
    github.latest = "engine-old"
    with pytest.raises(SystemExit, match="could not be read"):
        run("plan")
