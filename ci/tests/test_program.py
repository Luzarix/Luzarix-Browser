"""The program's version, its update key and what the installer is built with."""

from __future__ import annotations

import base64
import json
import re
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import program_build  # noqa: E402
import program_key  # noqa: E402
import program_try  # noqa: E402
import program_version  # noqa: E402

SEED = bytes(range(32))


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


def test_a_signature_holds_for_its_file_and_names_the_version():
    key = program_key.update_key(SEED)
    public = program_key.raw_public(key)
    signature = program_key.signature_text(key, b"installer", "setup.exe", "0.2.0", at=1)
    _, line, comment, _ = base64.b64decode(signature).decode().splitlines()
    assert comment == "trusted comment: timestamp:1\tfile:setup.exe\tversion:0.2.0" and base64.b64decode(line)[:2] == b"ED"
    assert program_key.signed_version(public, signature, b"installer") == "0.2.0"
    assert program_key.signed_version(public, signature, b"another") is None
    stranger = program_key.raw_public(program_key.update_key(bytes(32)))
    assert program_key.signed_version(stranger, signature, b"installer") is None
    # Another version under the same signature: the comment is signed too.
    forged = base64.b64decode(signature).decode().replace("version:0.2.0", "version:9.0.0")
    assert program_key.signed_version(public, base64.b64encode(forged.encode()).decode(), b"installer") is None


def test_the_published_key_is_whole():
    whole = base64.b64decode(program_key.PUBLISHED)
    assert whole == b"Ed" + program_key.key_id(program_key.published_public()) + program_key.published_public()
    shown = base64.b64decode(program_key.public_text(program_key.published_public())).decode().splitlines()
    assert shown[1] == program_key.PUBLISHED


def test_the_update_key_is_not_the_release_key():
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

    release = Ed25519PrivateKey.from_private_bytes(SEED)
    assert program_key.raw_public(release) != program_key.raw_public(program_key.update_key(SEED))


def test_only_a_release_and_a_trial_get_an_update_key(tmp_path: Path):
    assert program_build.settings(None, None) == {"plugins": {"updater": {}}}
    released = program_build.settings(program_key.published_public(), None)["plugins"]["updater"]
    assert list(released) == ["pubkey"]
    trial = program_build.settings(program_key.raw_public(program_key.update_key(SEED)), program_try.ENDPOINT)
    assert trial["plugins"]["updater"]["endpoints"] == [program_try.ENDPOINT]
    assert trial["plugins"]["updater"]["dangerousInsecureTransportProtocol"]


def test_the_trial_announces_the_installer_beside_it(tmp_path: Path):
    installer = tmp_path / program_build.installer_name("99.0.0")
    installer.write_bytes(b"MZ")
    updates = program_build.trial_updates(installer, "99.0.0", program_try.ENDPOINT, SEED)
    program = updates["platforms"][program_build.PLATFORM]
    assert program["url"] == f"http://127.0.0.1:{program_try.PORT}/Luzarix-Browser-99.0.0-setup.exe"
    public = program_key.raw_public(program_key.update_key(SEED))
    assert program_key.signed_version(public, program["signature"], b"MZ") == updates["version"] == "99.0.0"


def test_programs_look_where_releases_put_their_updates():
    settings = json.loads((program_build.MANAGER / "src-tauri" / "tauri.conf.json").read_text(encoding="utf-8"))
    updater = settings["plugins"]["updater"]
    assert updater["endpoints"] == ["https://github.com/Luzarix/Luzarix-Browser/releases/latest/download/updates.json"]
    assert updater["requireSignedVersion"] and not updater["pubkey"]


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
