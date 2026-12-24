"""Transfer: export a profile into one encrypted file, look into it, import it, read the continuity report."""

import tempfile
import time
from pathlib import Path

from luzarix_browser import Client

PASSWORD = "a password you pass on by another channel"

with Client.connect(client="guide/1.0", events=["profile.state"]) as browser:
    # The receiving side gives this code to the sender, who then needs no password.
    print("my recipient code:", browser.transfer.identity()["recipient_code"][:4] + "...")

    browser.profiles.create(meta={"name": "Traveller"})
    # A run and a clean stop: the service notes what the profile holds, for the report on the other side.
    browser.profiles.start(profile="Traveller")
    browser.wait_event("profile.state", lambda p: p["status"] == "running", timeout=120)
    browser.profiles.stop(profile="Traveller")

    sizes = browser.profiles.export_preview(profiles=["Traveller"])
    print("preview:", sorted(sizes))

    with tempfile.TemporaryDirectory() as folder:
        file = str(Path(folder) / "traveller.lbprofile")
        written = browser.profiles.export(profiles=["Traveller"], to=file, mode="copy",
                                          protect={"password": PASSWORD})
        print("written:", written["profiles"], "profile,", written["size_bytes"], "bytes")

        preview = browser.profiles.import_preview(path=file, password=PASSWORD)
        print("in the file:", [row["name"] for row in preview["profiles"]])

        # `import` is a word of Python, so the method is called by its name.
        imported = browser.call("profiles.import", {"path": file, "password": PASSWORD, "on_conflict": "copy"})
    copy = imported["profiles"][0]["id"]

    # The first start compares what the profile holds here with what it held there.
    browser.profiles.start(profile=copy)
    browser.wait_event("profile.state", lambda p: p["status"] == "running" and p["id"] == copy, timeout=120)
    continuity = None
    for _ in range(50):
        continuity = browser.profiles.get(profile=copy).get("continuity")
        if continuity:
            break
        time.sleep(0.1)
    print("continuity:", continuity)

    browser.profiles.stop(profile=copy)
    browser.profiles.delete(profile=copy)
    browser.profiles.delete(profile="Traveller")
