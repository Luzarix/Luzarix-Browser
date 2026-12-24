"""Profiles: create, lock a value, generate the model again, choose keyboard and place, clone."""

from luzarix_browser import Client, Conflict

with Client.connect(client="guide/1.0") as browser:
    created = browser.profiles.create(
        meta={"name": "Berlin shop", "tags": ["shop"]},
        device={"generate": {"os": "windows", "country": "DE", "constraints": {"cores": 8}}},
    )
    profile = created["profile"]
    print("cores:", profile["device"]["cpu"]["cores"], "seed kept:", bool(profile["noise"]["seed"]))

    # A name is taken only once.
    try:
        browser.profiles.create(meta={"name": "Berlin shop"})
    except Conflict as refused:
        print("refused:", refused.kind)

    # Mark what you fixed by hand, so that tools which generate the model again keep it.
    locked = browser.profiles.update(profile="Berlin shop", locks=["device.cpu.cores"],
                                     if_revision=profile["revision"])["profile"]

    # A new model and seed for a stopped profile. To sites this is another computer.
    fresh = browser.fingerprint.generate(os="windows", country="DE",
                                         constraints={"cores": locked["device"]["cpu"]["cores"]})
    device = fresh["device"]

    # Keyboard and places: "auto" follows the proxy's exit country; anything else is fixed.
    keyboards = browser.fingerprint.catalog.list()["keyboards"]
    print("keyboards:", len(keyboards), "de-DE" in keyboards)
    device["keyboard"] = "de-DE"
    updated = browser.profiles.update(
        profile="Berlin shop",
        device=device,
        noise=fresh["noise"],
        locale={
            "languages": ["de-DE", "de", "en-US", "en"],
            "timezone": "Europe/Berlin",
            "geolocation": {"latitude": 52.52, "longitude": 13.405, "accuracy_m": 60},
        },
    )["profile"]
    print("revision:", updated["revision"], "keyboard:", updated["device"]["keyboard"])

    report = browser.fingerprint.validate(device=updated["device"], locale=updated["locale"],
                                          exit_country="DE")
    print("validator score:", report["score"], [finding["rule"] for finding in report["findings"]])

    browser.profiles.clone(profile="Berlin shop", name="Berlin shop 2", fresh_fingerprint=True)
    print("profiles:", sorted(row["name"] for row in browser.profiles.list(search="Berlin")["profiles"]))

    for name in ("Berlin shop", "Berlin shop 2"):
        browser.profiles.delete(profile=name)
