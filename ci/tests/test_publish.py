"""The history rewrite rules of the first publication cover what old commits held, and leave nothing the scan finds."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import publish  # noqa: E402
import scan_public  # noqa: E402

OLD_LINES = [
    "1. `an internal document` — where we are",
    "2. `…/progress notes/stages/<current stage>.md` — work units of the stage.",
    "3. Only the sections of `an internal document`",
    "(`a local folder`, one version at a time; never on M:, C: or D:); CI builds releases only.",
    'target-dir = "a local folder"',
    "# Rust build output (normally redirected to a local folder by service/.cargo/config.toml)",
    "lbctl engines install --dev-path a local folder",
]


@pytest.mark.parametrize("line", OLD_LINES)
def test_an_old_line_comes_out_clean(line):
    assert scan_public.scan_line(line), "the sample should have been caught by the scan"
    assert scan_public.scan_line(publish.apply_rules(line)) == [], publish.apply_rules(line)


def test_harmless_text_is_left_as_it_is():
    text = "The engine is built by GitHub Actions (docs/ci.md); keys are repository secrets."
    assert publish.apply_rules(text) == text
