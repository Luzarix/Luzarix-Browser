"""A portable copy of the program: the client starts its `lbd` and talks to that one, not to the user's."""

from __future__ import annotations

import shutil
import sys

import pytest
from conftest import built_or_skip

from luzarix_browser import Client
from luzarix_browser.endpoint import PORTABLE_FOLDER, api_endpoint


@pytest.mark.skipif(sys.platform != "win32", reason="archives are for Windows")
def test_a_portable_copy_has_a_service_of_its_own(tmp_path, monkeypatch):
    lbd, _ = built_or_skip()
    for name in ("LB_DATA_DIR", "LB_API_ENDPOINT"):
        monkeypatch.delenv(name, raising=False)
    monkeypatch.setenv("LB_GEO_OFFLINE", "1")
    copy = tmp_path / "Browser ä"
    data = copy / PORTABLE_FOLDER
    data.mkdir(parents=True)
    monkeypatch.setenv("LB_LBD", shutil.copy(lbd, copy))
    own = api_endpoint()
    with Client.connect(client="python-tests-portable/1.0") as client:
        assert client.service.info()["data_dir"] == str(data)
        client.service.shutdown()
    data.rename(copy / "moved away")
    assert own.startswith(api_endpoint() + "-")
