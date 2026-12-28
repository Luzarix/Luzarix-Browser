"""The run of the manager's interface checks leaves none out."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import manager_ui  # noqa: E402


def test_every_script_of_the_interface_is_run():
    folder = manager_ui.MANAGER / "tests" / "ui"
    scripts = {file.name for file in folder.glob("*.mjs")} - {"cdp.mjs"}
    run = [*manager_ui.CHECKS.values(), *manager_ui.ARRIVING_CHECKS.values()]
    assert {arguments[0] for arguments in run} == scripts
