"""Packaging: a reproducible zip, a manifest that validates and verifies, and the download path back."""

from __future__ import annotations

import base64
import json
from pathlib import Path

import jsonschema
import pytest
from fetch_artifact import fetch
from package import RESOURCES, built_folder_files, package, resource_files
from signing import verify
from symbols import fetch_symbols

SCHEMA = Path(__file__).resolve().parents[3] / "docs" / "reference" / "engines.schema.json"
SEED = bytes(range(32))
FILES = ["chrome.exe", "chrome.dll", "locales/en-US.pak", "resources.pak"]


@pytest.fixture
def out_dir(tmp_path):
    out = tmp_path / "out"
    (out / "locales").mkdir(parents=True)
    for rel in FILES:
        (out / rel).write_bytes(f"content of {rel}".encode())
    (out / "chrome.dll.pdb").write_bytes(b"symbols")
    return out


def make(out_dir, dest, seed=SEED):
    return package(out_dir, FILES, dest, "158.0.8127.107", 1, "https://example.invalid/r", seed)


def test_manifest_validates_and_is_signed(out_dir, tmp_path):
    manifest = json.loads(make(out_dir, tmp_path / "pkg").read_text(encoding="utf-8"))
    jsonschema.Draft202012Validator(json.loads(SCHEMA.read_text(encoding="utf-8"))).validate(manifest)
    assert verify(manifest)
    assert {a["kind"] for a in manifest["assets"]} == {"engine", "symbols"}
    manifest["build"] = 2
    assert not verify(manifest)


def test_the_engine_zip_is_reproducible(out_dir, tmp_path):
    first = json.loads(make(out_dir, tmp_path / "one").read_text(encoding="utf-8"))
    second = json.loads(make(out_dir, tmp_path / "two").read_text(encoding="utf-8"))
    assert first["assets"][0]["sha256"] == second["assets"][0]["sha256"]


def test_a_package_can_be_fetched_back(out_dir, tmp_path):
    manifest_path = make(out_dir, tmp_path / "pkg")
    public = base64.b64decode(json.loads(manifest_path.read_text())["signature"]["public_key"])
    folder = fetch(str(manifest_path), tmp_path / "engines", public)
    assert sorted(p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file()) == sorted(FILES)
    symbols = fetch_symbols(str(manifest_path), tmp_path / "symbols", public)
    assert (symbols / "chrome.dll.pdb").read_bytes() == b"symbols"


def test_an_engine_is_fetched_by_the_updates_of_a_release(out_dir, tmp_path):
    folder = tmp_path / "release"
    manifests = [json.loads(package(out_dir, FILES, folder, version, 1, "https://example.invalid/r", SEED)
                            .read_text(encoding="utf-8")) for version in ("158.0.8127.107", "159.0.8154.58")]
    (folder / "updates.json").write_text(json.dumps({"version": "0.1.0", "engine": {"manifests": manifests}}))
    updates = str(folder / "updates.json")
    assert fetch(updates, tmp_path / "engines").name == "159.0.8154.58-lb1"
    assert fetch(updates, tmp_path / "engines", wanted="158.0.8127.107-lb1").name == "158.0.8127.107-lb1"
    with pytest.raises(SystemExit, match="no engine 160.0.1.1-lb1"):
        fetch(updates, tmp_path / "engines", wanted="160.0.1.1-lb1")


def test_unsigned_or_tampered_packages_are_refused(out_dir, tmp_path):
    unsigned = make(out_dir, tmp_path / "unsigned", seed=None)
    with pytest.raises(SystemExit, match="signature"):
        fetch(str(unsigned), tmp_path / "a")
    assert fetch(str(unsigned), tmp_path / "b", allow_unsigned=True).exists()
    signed = make(out_dir, tmp_path / "signed")
    zip_path = next((tmp_path / "signed").glob("*-x86_64.zip"))
    zip_path.write_bytes(zip_path.read_bytes() + b"tampered")
    with pytest.raises(SystemExit, match="SHA-256"):
        fetch(str(signed), tmp_path / "c")


def test_the_unsigned_placeholder_never_verifies():
    from signing import UNSIGNED

    for build in range(64):
        manifest = {"format": "lbe/1", "version": "158.0.8127.107", "build": build, "signature": UNSIGNED}
        assert not verify(manifest), build


def test_a_symbols_archive_too_big_for_a_release_is_left_out(out_dir, tmp_path, monkeypatch):
    monkeypatch.setattr("package.MAX_ASSET_BYTES", 10)
    manifest = json.loads(make(out_dir, tmp_path / "pkg").read_text(encoding="utf-8"))
    assert {a["kind"] for a in manifest["assets"]} == {"engine"}
    assert not list((tmp_path / "pkg").glob("*-symbols.zip"))


def test_resources_and_dictionaries_stand_where_the_engine_reads_them(out_dir):
    assert resource_files(out_dir) == list(RESOURCES.values())
    assert (out_dir / "MEIPreload" / "preloaded_data.pb").stat().st_size > 1000
    with pytest.raises(SystemExit, match="hyphen-data"):
        built_folder_files(out_dir)
    (out_dir / "hyphen-data").mkdir()
    (out_dir / "hyphen-data" / "hyph-de-1996.hyb").write_bytes(b"x")
    assert built_folder_files(out_dir) == ["hyphen-data/hyph-de-1996.hyb"]
