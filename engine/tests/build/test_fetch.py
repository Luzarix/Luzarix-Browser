import hashlib

import fetch
import pytest
from common import Layout

CONTENT = b"\xfflprofi\x81 a profile"
COMMIT = "0" * 40


def layout(tmp_path, sha1: str) -> Layout:
    found = Layout(tmp_path, "159.0.0.1")
    build = found.src / "chrome" / "build"
    build.mkdir(parents=True)
    (build / "win64.pgo.txt").write_text(f"chrome-win64-1-2-{sha1}-{COMMIT}.profdata\n", encoding="utf-8")
    return found


@pytest.fixture
def server(monkeypatch):
    asked = []

    def download(url, target):
        asked.append(url)
        target.write_bytes(CONTENT)

    monkeypatch.setattr(fetch, "download", download)
    return asked


def test_the_profile_of_the_sources_is_fetched(tmp_path, server):
    sha1 = hashlib.sha1(CONTENT).hexdigest()
    target = fetch.fetch_profile(layout(tmp_path, sha1))
    assert target.read_bytes() == CONTENT and target.parent.name == "pgo_profiles"
    assert server == [f"https://storage.googleapis.com/chromium-optimization-profiles/pgo_profiles/{target.name}"]


def test_another_file_under_the_name_is_refused(tmp_path, server):
    with pytest.raises(SystemExit, match="SHA-1 mismatch"):
        fetch.fetch_profile(layout(tmp_path, "a" * 40))
    assert not list(tmp_path.rglob("*.profdata"))


def test_a_name_of_another_shape_is_refused(tmp_path, server):
    with pytest.raises(SystemExit, match="not a profile name"):
        fetch.fetch_profile(layout(tmp_path, "short"))
    assert not server
