"""The program's version, its update key and the manifest an installed copy reads."""

from __future__ import annotations

import base64
import hashlib
import json
import re
import sys
from datetime import UTC, datetime
from pathlib import Path

import pytest
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import program_build  # noqa: E402
import program_key  # noqa: E402
import program_release  # noqa: E402
import program_try  # noqa: E402
import program_version  # noqa: E402

SEED = bytes(range(32))
REPOSITORY = "owner/name"


def test_the_repository_has_one_program_version():
    assert program_version.version()


def test_a_version_is_written_into_both_manifests(tmp_path: Path):
    for name in program_version.MANIFESTS:
        (tmp_path / name).parent.mkdir(parents=True)
        (tmp_path / name).write_text('[package]\nversion = "0.1.0"\n\n[dependencies]\nx = { version = "2" }\n')
    program_version.write("0.2.0", tmp_path)
    assert program_version.version(tmp_path) == "0.2.0"
    one = tmp_path / program_version.MANIFESTS[0]
    one.write_text(one.read_text().replace("0.2.0", "0.3.0"))
    with pytest.raises(SystemExit):
        program_version.version(tmp_path)


def lines_of(text: str) -> list[str]:
    return base64.b64decode(text).decode().splitlines()


def check(public_text: str, signature_text: str, content: bytes) -> str:
    """Checks a signature as minisign does and returns its trusted comment."""
    public = base64.b64decode(lines_of(public_text)[1])
    _, signature, comment, whole = lines_of(signature_text)
    signature = base64.b64decode(signature)
    assert (public[:2], signature[:2]) == (b"Ed", b"ED")
    assert public[2:10] == signature[2:10]
    key = Ed25519PublicKey.from_public_bytes(public[10:])
    key.verify(signature[10:], hashlib.blake2b(content, digest_size=64).digest())
    trusted = comment.removeprefix("trusted comment: ")
    key.verify(base64.b64decode(whole), signature[10:] + trusted.encode())
    return trusted


def test_a_signature_holds_for_its_file_and_names_the_version():
    key = program_key.update_key(SEED)
    signature = program_key.signature_text(key, b"installer", "setup.exe", "0.2.0", at=1)
    assert check(program_key.public_text(key), signature, b"installer") == \
        "timestamp:1\tfile:setup.exe\tversion:0.2.0"
    with pytest.raises(InvalidSignature):
        check(program_key.public_text(key), signature, b"another")


def test_the_update_key_is_not_the_release_key():
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

    release = Ed25519PrivateKey.from_private_bytes(SEED)
    assert program_key.raw_public(release) != program_key.raw_public(program_key.update_key(SEED))


def test_a_build_without_the_seed_gets_no_key():
    assert program_build.settings(None, None) == {"plugins": {"updater": {}}}
    trial = program_build.settings("key", program_try.ENDPOINT)["plugins"]["updater"]
    assert trial["dangerousInsecureTransportProtocol"] and trial["endpoints"] == [program_try.ENDPOINT]


def test_only_the_announced_release_is_published(tmp_path: Path):
    url = program_build.release_url(REPOSITORY, "0.2.0")
    content = program_build.manifest("0.2.0", url, "signature", "", datetime(2027, 1, 15, tzinfo=UTC))
    assert content["pub_date"] == "2027-01-15T00:00:00Z"
    (tmp_path / program_build.MANIFEST).write_text(json.dumps(content))
    with pytest.raises(SystemExit):
        program_release.ready(tmp_path, REPOSITORY)
    installer = tmp_path / program_build.installer_name("0.2.0")
    installer.write_bytes(b"MZ")
    assert program_release.ready(tmp_path, REPOSITORY) == ("0.2.0", installer)
    with pytest.raises(SystemExit):
        program_release.ready(tmp_path, "somebody/else")


def announced(folder: Path, version: str) -> Path:
    url = program_build.release_url(REPOSITORY, version)
    content = program_build.manifest(version, url, "signature", "", datetime(2027, 1, 15, tzinfo=UTC))
    (folder / program_build.MANIFEST).write_text(json.dumps(content))
    (folder / program_build.installer_name(version)).write_bytes(b"MZ")
    return folder


def test_a_version_below_one_is_a_pre_release_of_its_commit(tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    asked = []
    monkeypatch.setattr(program_release, "gh", lambda *arguments, check=True: asked.append(arguments) or 1)
    (tmp_path / "0.1.0.md").write_text("What is in it.")
    program_release.publish(announced(tmp_path, "0.1.0"), REPOSITORY, "c0de", tmp_path)
    program_release.publish(announced(tmp_path, "1.0.0"), REPOSITORY, "c0de", tmp_path)
    first, final = (one for one in asked if one[:2] == ("release", "create") and one[2].startswith("program-") and
                    one[2] != program_release.CHANNEL_TAG)
    assert first[2] == "program-0.1.0" and "--prerelease" in first and "--latest" not in first
    assert first[first.index("--notes-file") + 1] == str(tmp_path / "0.1.0.md")
    assert first[first.index("--target") + 1] == "c0de"
    assert "--latest" in final and "--prerelease" not in final and "--notes" in final


def test_the_trial_refuses_to_run_outside_a_github_job(monkeypatch: pytest.MonkeyPatch):
    monkeypatch.delenv("GITHUB_ACTIONS", raising=False)
    with pytest.raises(SystemExit, match="temporary machine"):
        program_try.main(["install", "."])


def test_the_installer_names_the_same_texts_in_every_language():
    folder = program_build.MANAGER / "src-tauri"
    nsis = json.loads((folder / "tauri.conf.json").read_text(encoding="utf-8"))["bundle"]["windows"]["nsis"]
    files = nsis["customLanguageFiles"]
    assert sorted(files) == sorted(nsis["languages"])
    texts = {language: dict(re.findall(rf'^LangString (\w+) \${{LANG_{language.upper()}}} "(.+)"$',
                                       (folder / file).read_text(encoding="utf-8"), re.MULTILINE))
             for language, file in files.items()}
    assert set(texts["English"]) == set(texts["Russian"]) and len(texts["English"]) == 28
    assert "internet" in texts["English"]["webview2AbortError"] and "интернет" in texts["Russian"]["webview2AbortError"]
