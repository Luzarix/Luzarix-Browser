"""The extension of `menus_check.py`: a button of the toolbar whose popup is one plain colour."""

from __future__ import annotations

import json
from pathlib import Path

EXTENSION_COLOUR = [200, 30, 90]
# The extension opens its popup when the page asks for it by its address; worker and popup answer the same way.
# Chrome ends an idle worker and starts it again: only the first start says "ready".
MANIFEST = {"manifest_version": 3, "name": "Menus check", "version": "1.0", "permissions": ["tabs"],
            "action": {"default_popup": "popup.html"}, "background": {"service_worker": "worker.js"}}
WORKER = """chrome.tabs.onUpdated.addListener((id, change) => {
  if (change.url?.endsWith("#open")) chrome.action.openPopup();
});
const ready = async () => {
  const [tab] = await chrome.tabs.query({url: "http://*/*", status: "complete"});
  if (tab) chrome.tabs.update(tab.id, {url: tab.url + "#ready"});
  else setTimeout(ready, 200);
};
chrome.runtime.onInstalled.addListener(ready);
"""
POPUP = """<!doctype html><meta charset="utf-8">
<style>body{margin:0;width:240px;height:160px;background:#c81e5a}</style><script src="popup.js"></script>
"""
POPUP_SCRIPT = """const say = async (what) => {
  const [tab] = await chrome.tabs.query({active: true, currentWindow: true});
  chrome.tabs.update(tab.id, {url: tab.url.split("#")[0] + "#" + what});
};
addEventListener("load", () => say("shown"));
addEventListener("mousedown", () => say("pressed"));
"""


def write_extension(folder: Path) -> Path:
    folder.mkdir(parents=True)
    files = {"manifest.json": json.dumps(MANIFEST), "worker.js": WORKER, "popup.html": POPUP, "popup.js": POPUP_SCRIPT}
    for name, text in files.items():
        (folder / name).write_text(text, encoding="utf-8")
    return folder
