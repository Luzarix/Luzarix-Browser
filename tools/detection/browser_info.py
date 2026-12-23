"""What can be told about a browser build from its folder."""

from __future__ import annotations

from pathlib import Path


def browser_version(exe: Path) -> str:
    """The version named by the `<version>.manifest` file next to a Chromium executable (Chrome for Testing and the
    engine package both carry one); "unknown" without it."""
    manifests = sorted(exe.parent.glob("*.manifest"))
    return manifests[0].stem if manifests else "unknown"
