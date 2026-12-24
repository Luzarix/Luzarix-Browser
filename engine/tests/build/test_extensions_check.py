"""Pure parts of the check of extensions (WU-B6-03)."""

from __future__ import annotations

import base64
import hashlib
import json

import extensions_check
from extensions_check import ID

SITE = "https://www.example.com/"
REFERENCE = {"worker": {"runtime": ["id"]}, "content": ["runtime"], "page": ["app"], "sites": {SITE: ["app", "runtime"]}}
MODEL = {"device": {"cpu": {"cores": 4}, "memory_gb": 8}}
HIDDEN = {"seen.txt": "TypeError: Failed to fetch", "hidden.txt": "TypeError: Failed to fetch",
          "manifest.json": "TypeError: Failed to fetch"}
REPORT = {"mark": "one", "self": {"installType": "normal", "enabled": True, "mayDisable": True},
          "names": {"runtime": ["id"]}, "content": ["runtime"], "processors": [4, 4], "cores": 4, "memory": 7.9 * 2**30}
ON = {"runs": ID, "report": REPORT, "names": ["app"], "files": {**HIDDEN, "seen.txt": 200}}
OFF = {"runs": None, "report": None, "names": ["app"], "files": HIDDEN}
LISTED = {"id": ID, "name": "Check of extensions", "version": "1.2.3", "enabled": True, "pinned": True}
SEEN = {
    "before": OFF, "none": {"extensions": []}, "sites": {SITE: ["app", "runtime"]},
    "installed": {"answer": LISTED, "told": True}, "on": ON, "foreign": HIDDEN,
    "off": {"answer": {**LISTED, "enabled": False, "pinned": False}, "told": True}, "page off": OFF,
    "listed": [{**LISTED, "enabled": False}], "again": ON, "again listed": [LISTED], "not named": OFF, "removed": {},
    "after": {"extensions": []}, "twice": "not_found", "broken": "invalid_params", "waiting": ON,
    "waiting listed": [LISTED],
}


def test_the_sample_has_the_id_of_its_key():
    digest = hashlib.sha256(base64.b64decode(extensions_check.KEY)).hexdigest()[:32]
    assert "".join(chr(ord("a") + int(digit, 16)) for digit in digest) == ID
    manifest = json.loads((extensions_check.TESTS / "sample" / "manifest.json").read_text(encoding="utf-8"))
    assert (manifest["name"], manifest["version"]) == ("Check of extensions", "1.2.3")
    assert "key" not in manifest


def test_an_extension_as_in_chrome_passes():
    assert extensions_check.failures(SEEN, REFERENCE, MODEL) == []


def test_each_difference_is_named():
    seen = json.loads(json.dumps(SEEN))
    seen["on"]["report"]["self"]["installType"] = "development"
    seen["on"]["report"]["names"]["dns"] = ["resolve"]
    seen["on"]["report"]["processors"] = [16, 16]
    seen["on"]["files"]["hidden.txt"] = 200
    seen["again"]["report"]["mark"] = "two"
    seen["sites"][SITE] = ["app"]
    assert extensions_check.failures(seen, REFERENCE, MODEL) == [
        "it is a normal installation", "its worker has Chrome's APIs", "it reads the model's computer",
        "a page finds only what is shown", "its data survive", f"names of chrome on {SITE}"]
