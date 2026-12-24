"""Row 12 (WU-B2-12): a page finds only the fonts of the model, in every context and by every route — measuring text
(CSS matching), local() — while the fallback for characters renders as without a model; disabled, the fonts are the
host's. A font is found with the model when the host has it and the model's list covers its file: the family itself or
the family its file is named by (Yu Gothic UI is in the file of Yu Gothic), the rule of `core::FontNameSet`."""

from __future__ import annotations

import sys

from surfaces_run import results

FONTS_KEY = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts"

# The probe's families (engine/tests/surfaces/fonts/probe.js) -> the family of the catalogue that names their file.
FAMILY_FILES = {"Arial": "Arial", "Segoe UI": "Segoe UI", "Consolas": "Consolas", "Calibri": "Calibri",
                "Courier New": "Courier New", "Yu Gothic UI": "Yu Gothic", "MS PGothic": "MS Gothic",
                "Sitka Text": "Sitka", "Cascadia Code": "Cascadia Code", "Cascadia Mono": "Cascadia Mono",
                "Segoe UI Variable Display": "Segoe UI Variable", "Segoe Fluent Icons": "Segoe Fluent Icons",
                "Arial Narrow": "Arial Narrow"}
# local() names (PostScript or full names) -> the same.
LOCAL_FILES = {"Arial": "Arial", "ArialMT": "Arial", "Segoe UI": "Segoe UI", "Consolas": "Consolas",
               "Cascadia Code": "Cascadia Code", "Cascadia Mono": "Cascadia Mono",
               "Segoe Fluent Icons": "Segoe Fluent Icons"}


def host_faces() -> list[str] | None:
    """The face names of the fonts installed on this computer (both Fonts keys of the registry); None off Windows."""
    if sys.platform != "win32":
        return None
    import winreg
    faces = []
    for root in (winreg.HKEY_LOCAL_MACHINE, winreg.HKEY_CURRENT_USER):
        try:
            with winreg.OpenKey(root, FONTS_KEY) as key:
                for index in range(winreg.QueryInfoKey(key)[1]):
                    name = winreg.EnumValue(key, index)[0].split(" (")[0]
                    faces.extend(face.strip().lower() for face in name.split("&"))
        except OSError:
            continue
    return faces


def installed(family: str, faces: list[str] | None) -> bool:
    """Whether the host has a file of `family` (a face named by it or one of its styles)."""
    folded = family.lower()
    return faces is None or any(face == folded or face.startswith(folded + " ") for face in faces)


def expected_found(stock: dict, files: dict, model_fonts: list[str], faces: list[str] | None = None) -> dict:
    """What the model's device finds: what the host finds, where the model lists the font's file. A family whose file
    the host lacks is left out: Windows answers its name with another file (Arial Narrow with Arial's), which only
    the engine sees, so a page finds it exactly when that other file is listed."""
    listed = {name.lower() for name in model_fonts}
    return {name: bool(stock.get(name)) and files[name].lower() in listed for name in files
            if installed(files[name], faces)}


def judged(found: dict | None, expected: dict) -> dict:
    """The part of a run's answer that `expected` judges."""
    return {name: (found or {}).get(name) for name in expected}


def check_fonts(checks, contexts: list[str], stock: dict, model_run: dict, disabled: dict | None, model: dict) -> None:
    """`disabled`: a run with the surface left native, when there is one."""
    checks.surface = "fonts"
    faces = host_faces()
    for context in contexts:
        base, mine = results(stock, context).get("fonts") or {}, results(model_run, context).get("fonts") or {}
        off = results(disabled or {"reports": {}}, context).get("fonts") or {}
        found = expected_found(base.get("found") or {}, FAMILY_FILES, model["fonts"], faces)
        checks.expect(f"model A: {context} fonts found are the model's", judged(mine.get("found"), found) == found,
                      [found, mine.get("found")])
        local = expected_found(base.get("local") or {}, LOCAL_FILES, model["fonts"], faces)
        checks.expect(f"model A: {context} local() finds the model's fonts", judged(mine.get("local"), local) == local,
                      [local, mine.get("local")])
        checks.expect(f"model A: {context} fallback for characters renders as without a model",
                      mine.get("fallback") == base.get("fallback"), [base.get("fallback"), mine.get("fallback")])
        checks.expect(f"model A: {context} document.fonts.check as without a model",
                      mine.get("check") == base.get("check"), [base.get("check"), mine.get("check")])
        if disabled:
            checks.expect(f"disabled {context}: fonts native", off == base, [base, off])
