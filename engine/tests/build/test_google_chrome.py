"""Google Chrome as the updater gives it out, without asking its server."""

from __future__ import annotations

import io
import json
import struct
import zipfile

import google_chrome


def answer(status: str, *kinds: str) -> str:
    steps = [{"type": kind, "out": {"sha256": "ab"}, "urls": [{"url": "http://a/x"}, {"url": "https://a/x"}]}
             for kind in kinds]
    check = {"status": status, "nextversion": "1.2.3.4", "pipelines": [{"operations": steps}]}
    return google_chrome.GUARD + json.dumps({"response": {"apps": [{"updatecheck": check if kinds else
                                                                    {"status": status}}]}})


def test_the_packed_installer_is_taken_over_https():
    assert google_chrome.offered(answer("ok", "download", "xz", "crx3")) == ("1.2.3.4", ["https://a/x"], "ab")


def test_an_answer_without_it_is_none():
    assert google_chrome.offered(answer("noupdate")) is None
    assert google_chrome.offered(answer("ok", "download", "crx3")) is None


def test_the_installer_is_read_out_of_its_package():
    zipped = io.BytesIO()
    with zipfile.ZipFile(zipped, "w") as archive:
        archive.writestr("manifest.json", "{}")
        archive.writestr("1.2.3.4_installer.exe", b"MZ")
    package = b"Cr24" + struct.pack("<II", 3, 5) + b"12345" + zipped.getvalue()
    assert google_chrome.installer(package) == b"MZ"


def test_the_version_is_the_folder_beside_the_program(tmp_path):
    (tmp_path / "1.2.3.4").mkdir()
    (tmp_path / "Dictionaries").mkdir()
    assert google_chrome.version_of(tmp_path / "chrome.exe") == "1.2.3.4"


def test_an_archive_is_known_by_its_first_bytes(tmp_path):
    # An older 7-Zip lays `chrome.7z` beside the installer, a newer one a resource with another name into a folder.
    (tmp_path / "small.7z").write_bytes(google_chrome.ARCHIVE + b"1")
    inside = tmp_path / ".rsrc" / "B7" / "CHROME.PACKED.7Z"
    inside.parent.mkdir(parents=True)
    inside.write_bytes(google_chrome.ARCHIVE + b"12")
    (tmp_path / "notes.7z").write_bytes(b"text that is longer than both of them")
    assert [path.name for path in google_chrome.archives(tmp_path)] == ["CHROME.PACKED.7Z", "small.7z"]
