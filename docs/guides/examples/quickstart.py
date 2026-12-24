"""The first steps: a profile, a page, what the page shows."""

from luzarix_browser import Client

with Client.connect(events=["profile.*", "page.*"]) as browser:
    browser.profiles.create(meta={"name": "Shop"}, device={"generate": {"os": "windows", "country": "DE"}})
    browser.profiles.start(profile="Shop")
    browser.wait_event("profile.state", lambda p: p.get("status") == "running", timeout=120)
    browser.pages.open(profile="Shop", url="https://example.com/login")
    print(browser.tracer.snapshot(profile="Shop", format="text")["text"])
    browser.profiles.stop(profile="Shop")
