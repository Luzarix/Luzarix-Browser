"""Row 12 (WU-B2-12): a page finds only the fonts of the model, in every context and by every route — measuring text
(CSS matching), local() — while the fallback for characters renders as without a model; disabled, the fonts are the
host's. A font is found with the model when the host has it and the model's list covers its file: the family itself or
the family its file is named by (Yu Gothic UI is in the file of Yu Gothic), the rule of `core::FontNameSet`."""

from __future__ import annotations

from surfaces_run import results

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


def expected_found(stock: dict, files: dict, model_fonts: list[str]) -> dict:
    """What the model's device finds: what the host finds, where the model lists the font's file."""
    listed = {name.lower() for name in model_fonts}
    return {name: bool(stock.get(name)) and files[name].lower() in listed for name in files}


def check_fonts(checks, contexts: list[str], stock: dict, model_run: dict, disabled: dict, model: dict) -> None:
    for context in contexts:
        base, mine = results(stock, context).get("fonts") or {}, results(model_run, context).get("fonts") or {}
        off = results(disabled, context).get("fonts") or {}
        found = expected_found(base.get("found") or {}, FAMILY_FILES, model["fonts"])
        checks.expect(f"model A: {context} fonts found are the model's", mine.get("found") == found,
                      [found, mine.get("found")])
        local = expected_found(base.get("local") or {}, LOCAL_FILES, model["fonts"])
        checks.expect(f"model A: {context} local() finds the model's fonts", mine.get("local") == local,
                      [local, mine.get("local")])
        checks.expect(f"model A: {context} fallback for characters renders as without a model",
                      mine.get("fallback") == base.get("fallback"), [base.get("fallback"), mine.get("fallback")])
        checks.expect(f"model A: {context} document.fonts.check as without a model",
                      mine.get("check") == base.get("check"), [base.get("check"), mine.get("check")])
        checks.expect(f"disabled {context}: fonts native", off == base, [base, off])
