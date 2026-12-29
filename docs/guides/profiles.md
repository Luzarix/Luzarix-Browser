# Profiles

A profile is one browser identity: a device model, a seed, sessions and settings. Reference:
[`profile.md`](../reference/profile.md) (every field), [`api.md`](../reference/api.md) (every method).

<!-- example: examples/profiles.py -->
```python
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
```

## What to know

- **Create.** `device` is `{"generate": {...}}` (without it: a model like this computer) or `{"model": {...}}`. The
  request takes `os`, `country`, `class` (`desktop`, `laptop`), `seed` and `constraints` (`cores`, `memory_gb`,
  `screen`, `gpu_vendor`). The same request with the same seed gives the same model. `like_host: true` takes this
  computer's real values: all such profiles look like one computer to a site. Card, processors and screen are those of a
  computer that was sold, so a small computer cannot make every `class`:
  the call then fails and says why (`classes` of `fingerprint.catalog.list` names the possible ones).
  The card is this computer's own or one of its architecture. A card the catalogue does not know is read with an engine
  first, which takes a few seconds once; without an engine the call fails with `engine_unavailable`.
- **Update** replaces each section you give (`meta`, `device`, `locale`, `network`, …) as a whole, so read the profile,
  change it and send the section back. `if_revision` makes the call fail with `conflict` when somebody changed the
  profile in between. `device` and `noise` need the profile stopped.
- **Fixed fields.** `locks` lists paths you set by hand (`device.cpu.cores`, `device.screens[0]`, `locale.timezone`).
  They are a note to whatever generates the model again: pass the locked values on as constraints or copy them over,
  as the example does. `profiles.update` itself replaces what you send, locked or not. `profiles.create` takes `locks`
  too.
- **Generating again** gives a site another computer. Sessions stay, but a site may ask for a new sign-in.
- **Keyboard and places.** `device.keyboard`, `locale.languages` and `locale.timezone` accept `"auto"`: the service
  takes them from the exit's country at the first start and keeps them (`state.json`). `locale.geolocation` is
  `"auto"`, `"block"` or a fixed position. The keyboards the service knows: `fingerprint.catalog.list`.
- **The way to the internet.** `network` holds a `proxy` of the list or `tor`; without either the profile uses the address
  of your computer ([proxies and Tor](proxies.md)).
- **The validator** scores how consistent a model is. `profiles.start` refuses a profile with errors
  (`validation_failed`) until you pass `confirm_errors`.
- **Owner.** A profile made by another program is changed, stopped or deleted only with `force: true`.

The command line does the same: `lbctl profiles` and `lbctl fingerprint`.

## Limits

- A generated model is built from the catalogue the service ships; `constraints` it cannot meet are refused.
- A profile of another OS than your computer's carries weaker signals; the validator says which.
