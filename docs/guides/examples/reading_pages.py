"""Reading a page: the page model and its text form, queries, element actions, watching, the network log."""

from luzarix_browser import Client

PAGE = "https://example.com/login"

with Client.connect(client="guide/1.0", events=["profile.state", "network.request", "tracer.changed"]) as browser:
    browser.profiles.create(meta={"name": "Reader"})
    browser.profiles.start(profile="Reader")
    browser.wait_event("profile.state", lambda p: p["status"] == "running", timeout=120)

    browser.network.log.subscribe(profile="Reader", enabled=True, url_contains="example.com")
    browser.network.rules.set(profile="Reader", rules=[
        {"url_pattern": "*://ads.example/*", "action": "block"},
    ])
    browser.pages.open(profile="Reader", url=PAGE)
    browser.pages.navigate(profile="Reader", url=PAGE)
    request = browser.wait_event("network.request", timeout=30)
    print("request:", request.params["method"], request.params["url"])

    snapshot = browser.tracer.snapshot(profile="Reader", format="text")
    print(snapshot["text"])

    buttons = browser.tracer.query(profile="Reader", query={"role": {"role": "button", "name": "Sign in"}})
    print("found:", [node["ref"] for node in buttons["nodes"]])
    under = browser.tracer.at_point(profile="Reader", x=800, y=288)
    print("at 800,288:", under["node"]["role"], under["node"]["name"])

    email = {"query": {"css": "#email"}}
    browser.element.type(profile="Reader", element=email, text="ann@example.com", clear=True)
    browser.element.click(profile="Reader", element={"ref": buttons["nodes"][0]["ref"]})

    changes = browser.tracer.diff(profile="Reader", since=snapshot["revision"])
    print("revision:", changes["revision"])
    watch = browser.tracer.watch(profile="Reader", min_interval_ms=500)
    # tracer.changed events arrive from here on, when the page changes.
    browser.tracer.unwatch(profile="Reader", watch=watch["watch"])

    browser.profiles.stop(profile="Reader")
    browser.profiles.delete(profile="Reader")
