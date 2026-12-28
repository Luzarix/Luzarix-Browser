# Transfer between computers

One encrypted, signed file, `.lbprofile`, carries profiles to another manager: the same device model and seed, cookies
and site data, the proxy. Reference: [`transfer.md`](../reference/transfer.md).

<!-- example: examples/transfer.py -->
```python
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
```

## What to know

- **Protection**: `{"recipients": ["lbr1…"]}` (the recipient's code from `transfer.identity`, only they can open it) or
  `{"password": "…"}`. Known senders are kept with `transfer.contacts.add`.
- **Move or copy.** `mode: "move"` (default) marks your profile as handed over: it does not start until
  `profiles.reclaim`. `"copy"` leaves it working; two copies used from two places are visible to sites.
- **Stopped profiles only.**
- **What travels**: the model, the seed, the state and site data always; history, passwords, the proxy and extensions
  unless `include` turns them off; caches only when asked (`caches`). Imported extensions stay off until
  `enable_extensions`.
- **Sizes**: `profiles.export_preview` lists bytes by part and by site. `exclude_sites` leaves a site's stored data
  out; you will most likely be signed out there.
- **Import**: `profiles.import_preview` shows sender, profiles and warnings and writes nothing. For a profile that is
  already there, `on_conflict` is `update` (replace when the file is newer) or `copy`.
- **Continuity report**: after the first start, `profiles.get` has `continuity`; an empty `differences` list means the
  profile holds what it held. The [keys](../reference/transfer.md#continuity-differences) say what differs.

## Limits

- The recipient's engine must be at least as new as the one that last ran the profile; the import installs a newer one
  when needed.
- A site may still ask for a new sign-in, for example when the address changes: the file cannot carry what the site
  keeps on its side.
