"""The page file of a hosted runner: only the parts that change nothing on the computer are tested here."""

from __future__ import annotations

import sys

import pytest

import ci_pagefile


def test_a_dos_path_becomes_an_nt_path_once():
    assert ci_pagefile.nt_path("D:\\pagefile.sys") == "\\??\\D:\\pagefile.sys"
    assert ci_pagefile.nt_path("\\??\\D:\\pagefile.sys") == "\\??\\D:\\pagefile.sys"


@pytest.mark.skipif(sys.platform != "win32", reason="Windows calls")
def test_a_privilege_every_process_holds_is_enabled_without_an_error():
    # The whole call path of the page file's privilege (handles, signatures), on a privilege that changes nothing.
    ci_pagefile.enable_privilege("SeChangeNotifyPrivilege")


@pytest.mark.skipif(sys.platform != "win32", reason="Windows calls")
def test_a_privilege_the_process_lacks_is_an_error_not_a_crash():
    with pytest.raises(OSError):
        ci_pagefile.enable_privilege("SeNoSuchPrivilege")


def test_the_report_only_reads(monkeypatch):
    monkeypatch.setattr(ci_pagefile.sys, "platform", "win32")
    monkeypatch.setattr(ci_pagefile, "commit_limit_gib", lambda: (16.0, 20.0))
    touched = []
    monkeypatch.setattr(ci_pagefile, "create_paging_file", lambda *args: touched.append(args))
    monkeypatch.setattr(ci_pagefile, "enable_privilege", lambda *args: touched.append(args))
    assert ci_pagefile.main(["--report"]) == 0
    assert touched == []
