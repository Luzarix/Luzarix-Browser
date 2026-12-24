"""Unit tests of the licence checker."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import check_licences as licences  # noqa: E402


def test_one_permissive_choice_is_enough_and_every_part_counts():
    assert licences.allowed("MIT OR Apache-2.0") and licences.allowed("MIT/Apache-2.0")
    assert licences.allowed("GPL-2.0-only OR MIT")
    assert licences.allowed("(MIT OR Apache-2.0) AND Unicode-3.0")
    assert licences.allowed("Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT")
    assert not licences.allowed("MIT AND GPL-3.0-or-later")
    assert not licences.allowed("(GPL-3.0-only OR AGPL-3.0-only) AND MIT")
    assert not licences.allowed("")


def test_a_refused_crate_is_named():
    packages = [{"name": "good", "version": "1.0.0", "license": "ISC"},
                {"name": "bad", "version": "2.0.0", "license": "AGPL-3.0-only"},
                {"name": "bare", "version": "3.0.0", "license": None}]
    assert licences.refused(packages) == ["bad 2.0.0: AGPL-3.0-only", "bare 3.0.0: no licence named"]
