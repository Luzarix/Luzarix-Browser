# Surface pages

One folder per surface of [`docs/reference/surfaces.md`](../../../docs/reference/surfaces.md); its `probe.js` registers a probe in
`self.LUZARIX_PROBES` that runs unchanged in a window and in every kind of worker. `harness/` holds the pages that run
all probes in every context — the main frame, a same-origin and a cross-site iframe, a dedicated, a shared and a
service worker — and post the results to `/report`; `harness/scaling.js` measures worker scaling. `models/` holds the
device models (`lbc/1` `model` objects) the checks start the engine with.

Beside the surfaces of the register: `integrity/` (the functions stay native, navigator has no own properties) and
`lies/` (what lie detectors read: property descriptors, function source text, errors of a wrong receiver, proxies and
prototype cycles, own property order and prototype chains, a frame the page creates itself), both compared with the
same engine without a model. `geolocation/probe.html` is a page of its own, loaded once the site has the permission.
A new row of the register gets a probe here (or a named check) and its entry in `engine/build/report_rows.py`.

Run (the engine runs offscreen on fresh profiles; nothing reaches the screen):

```
python engine/build/surfaces_check.py --out <folder>
```

The check serves these files from memory on two origins (`127.0.0.1` and `localhost`, so the second iframe is
cross-site), runs the engine without a model and with the models, and compares every context with the values the
model implies (`engine/build/surfaces_expect.py`), with request headers, and with the run without a model for the
native signals. Models reach the engine over `lbc/1` `contexts.open` (as the service sends them). The check writes
`report.json` and `report.html` into its folder; `engine/build/profile_report.py` makes the same report for any
profile ([`docs/reference/surfaces.md`](../../../docs/reference/surfaces.md)).
