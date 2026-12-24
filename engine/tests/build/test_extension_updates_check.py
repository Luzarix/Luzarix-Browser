"""Pure parts of the check of Chrome's extension updater (WU-B6-03)."""

from __future__ import annotations

import json
import urllib.request

from extension_updates_check import OWN_KEY, Store, failures, id_of
from extensions_check import ID, KEY

MODEL = {"device": {"os": {"build": "19045"}, "memory_gb": 8}}
REQUEST = {
    "@os": "win", "@updater": "chromecrx", "acceptformat": "crx3,download,puff,run,xz,zucc", "arch": "x64",
    "apps": [{"appid": ID, "version": "1.2.3"}], "dedup": "cr", "domainjoined": False, "hw": {"physmemory": 8},
    "ismachine": False, "os": {"platform": "Windows", "arch": "x86_64", "version": "10.0.19045.7462"},
    "prodversion": "159.0.0.0", "protocol": "4.0", "requestid": "{a}", "sessionid": "{b}",
    "updaterversion": "159.0.0.0",
}
INSTALLED = {ID: ["1.2.3", True], id_of(OWN_KEY): ["1.2.3", True]}
SEEN = {"before": 0, "asked": [{"request": REQUEST, "headers": {"user-agent": "Chrome", "x-goog-update-appid": ID}}],
        "agent": "Chrome", "listed": INSTALLED, "closed": 0, "closed listed": INSTALLED}


def test_the_keys_have_their_own_ids():
    assert id_of(KEY) == ID != id_of(OWN_KEY)


def test_a_request_as_in_chrome_passes():
    assert failures(SEEN, MODEL) == []


def test_each_difference_is_named():
    seen = json.loads(json.dumps(SEEN))
    request = seen["asked"][0]["request"]
    request["apps"].append({"appid": id_of(OWN_KEY), "version": "1.2.3"})
    request["hw"]["physmemory"] = 64
    request["os"]["version"] = "10.0.26200.7462"
    seen["closed"] = 1
    assert failures(seen, MODEL) == [
        "about the store's extension only", "with the version it has", "the system of the model",
        "the memory of the model", "a closed network lets nothing out"]
    assert "it asks once at the start" in failures({**SEEN, "asked": []}, MODEL)


def test_the_store_keeps_the_question_and_has_nothing_newer():
    store = Store()
    try:
        url = store.switch.partition("=")[2]
        question = urllib.request.Request(url, json.dumps({"request": REQUEST}).encode(), method="POST")
        body = urllib.request.urlopen(question, timeout=10).read().decode()
    finally:
        store.close()
    assert body.startswith(")]}'")
    assert json.loads(body[4:])["response"]["apps"][0]["updatecheck"] == {"status": "noupdate"}
    assert store.asked[0]["request"] == REQUEST
