"""The page file of a hosted runner: only the parts that change nothing on the computer are tested here."""

from __future__ import annotations

import ci_pagefile


def test_a_dos_path_becomes_an_nt_path_once():
    assert ci_pagefile.nt_path("D:\\pagefile.sys") == "\\??\\D:\\pagefile.sys"
    assert ci_pagefile.nt_path("\\??\\D:\\pagefile.sys") == "\\??\\D:\\pagefile.sys"


def test_the_report_only_reads(monkeypatch):
    monkeypatch.setattr(ci_pagefile.sys, "platform", "win32")
    monkeypatch.setattr(ci_pagefile, "commit_limit_gib", lambda: (16.0, 20.0))
    touched = []
    monkeypatch.setattr(ci_pagefile, "create_paging_file", lambda *args: touched.append(args))
    monkeypatch.setattr(ci_pagefile, "enable_privilege", lambda *args: touched.append(args))
    assert ci_pagefile.main(["--report"]) == 0
    assert touched == []
