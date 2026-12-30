"""The list of foreign code that goes with the programs."""

from __future__ import annotations

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import third_party  # noqa: E402


def crate(folder: Path, name: str, *needs: tuple[str, str | None], source: str | None = "registry") -> tuple[dict, dict]:
    """A package and its node; `needs` are other crates and what they are needed for (None: the program itself)."""
    place = folder / name
    place.mkdir()
    package = {"id": name, "name": name, "version": "1.0.0", "license": "MIT", "source": source, "repository": None,
               "authors": [f"{name.title()} <{name}@example.org>"], "manifest_path": str(place / "Cargo.toml")}
    return package, {"id": name, "deps": [{"pkg": other, "dep_kinds": [{"kind": kind}]} for other, kind in needs]}


def test_only_what_is_built_into_the_programs_is_listed(tmp_path: Path):
    made = [crate(tmp_path, "program", ("inner", None), ("tester", "dev"), ("builder", "build"), source=None),
            crate(tmp_path, "bench", ("counter", None), source=None),
            *(crate(tmp_path, name) for name in ("tester", "builder", "counter", "deepest")),
            crate(tmp_path, "inner", ("deepest", None))]
    metadata = {"packages": [package for package, _ in made], "workspace_members": ["program", "bench"],
                "resolve": {"nodes": [node for _, node in made]}}
    found = third_party.crates_of(metadata, ("program",))
    assert sorted(part.name for part in found) == ["deepest", "inner"]
    assert {part.authors for part in found} == {"Deepest", "Inner"}


def test_packages_for_development_are_left_out(tmp_path: Path):
    lock = {"": {}, "node_modules/shown": {"version": "2.0.0", "license": "ISC"},
            "node_modules/shown/node_modules/@scope/inner": {"version": "3.0.0", "license": "MIT"},
            "node_modules/tool": {"version": "1.0.0", "license": "MIT", "dev": True}}
    for place in lock:
        (tmp_path / place).mkdir(parents=True, exist_ok=True)
    (tmp_path / "package-lock.json").write_text(json.dumps({"packages": lock}), encoding="utf-8")
    assert sorted((p.name, p.version) for p in third_party.packages(tmp_path)) == [("@scope/inner", "3.0.0"), ("shown", "2.0.0")]


def test_equal_texts_are_written_once_and_no_part_is_left_out(tmp_path: Path):
    parts = set()
    for name, text in (("one", "Do what you like.\r\n"), ("two", "Do what you like.\n"), ("three", None)):
        (tmp_path / name).mkdir()
        if text:
            (tmp_path / name / "LICENSE-MIT").write_bytes(text.encode())
        parts.add(third_party.Part(name, "1.0.0", "MIT", f"https://example.org/{name}", "Somebody", tmp_path / name))
    written = third_party.text_of(parts)
    assert written.count("Do what you like.") == 1
    assert "- one 1.0.0 (MIT) https://example.org/one\n- two 1.0.0 (MIT) https://example.org/two\n\nDo what" in written
    assert "- three 1.0.0: MIT; Somebody; https://example.org/three" in written
