"""The history rewrite rules of the first publication cover what old commits held, and leave nothing the scan finds.
The samples are put together from parts: the rewrite must not change the tests of the rules in the public copy."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import publish  # noqa: E402
import scan_public  # noqa: E402

DEV = "Luzarix" + "Dev"
ROOT = "M:/" + "Projects/"
INTERNAL = "Workflow Builder (" + "Luzarix)/07.11." + "2025/modules/browser"
PROGRESS = "browser-" + "progress"
PLAN = "LUZARIX_BROWSER_" + "PLAN.ru.md"

OLD_LINES = [
    f"1. `{ROOT}{INTERNAL}/{PROGRESS}/STATE.md` — where we are",
    f"2. `…/{PROGRESS}/stages/<current stage>.md` — work units of the stage.",
    f"3. Only the sections of `{ROOT}{INTERNAL}/{PLAN}`",
    f"(`H:/{DEV}/chromium/<version>/`, one version at a time; never on M:, C: or D:); CI builds releases only.",
    f'target-dir = "C:/{DEV}/cargo-target-browser"',
    f"# Rust build output (normally redirected to C:/{DEV}/cargo-target-browser by service/.cargo/config.toml)",
    f"lbctl engines install --dev-path H:/{DEV}/chromium/158.0.8127.107/src/out/Default",
]


@pytest.mark.parametrize("line", OLD_LINES)
def test_an_old_line_comes_out_clean(line):
    assert scan_public.scan_line(line), "the sample should have been caught by the scan"
    assert scan_public.scan_line(publish.apply_rules(line)) == [], publish.apply_rules(line)


def test_harmless_text_is_left_as_it_is():
    text = "The engine is built by GitHub Actions (docs/ci.md); keys are repository secrets."
    assert publish.apply_rules(text) == text


def test_the_rules_do_not_rewrite_the_scanner_or_themselves():
    for name in ("scan_public.py", "publish.py", "tests/test_scan_public.py", "tests/test_publish.py"):
        source = (Path(publish.__file__).parent / name).read_text(encoding="utf-8")
        assert publish.apply_rules(source) == source, name


def test_pushes_use_the_cli_token_and_reset_other_credential_helpers():
    assert publish.CREDENTIALS == ("-c", "credential.helper=", "-c", "credential.helper=!gh auth git-credential")
