"""Create a profile, start it, open a page, read the page model as text, stop and delete the profile.

Run with the service installed (`lbd` on the PATH) or `LB_LBD` naming it: python examples/quickstart.py"""

from luzarix_browser import Client, NotFound

with Client.connect(events=["profile.*", "page.*"]) as browser:
    try:
        browser.profiles.delete(profile="Quickstart")
    except NotFound:
        pass
    created = browser.profiles.create(meta={"name": "Quickstart"}, device={"generate": {"os": "windows"}})
    print("profile", created["profile"]["id"])
    browser.profiles.start(profile="Quickstart")
    browser.wait_event("profile.state", lambda p: p.get("status") == "running", timeout=120)
    page = browser.pages.open(profile="Quickstart", url="https://example.com/")
    print("page", page["id"], page["title"])
    print(browser.tracer.snapshot(profile="Quickstart", format="text")["text"])
    browser.profiles.stop(profile="Quickstart")
    browser.profiles.delete(profile="Quickstart")
