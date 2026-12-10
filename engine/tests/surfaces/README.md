# Surface pages

One folder per surface of [`docs/surfaces.md`](../../../docs/surfaces.md); its `probe.js` registers a probe in
`self.LUZARIX_PROBES` that runs unchanged in a window and in every kind of worker. `harness/` holds the pages that run
all probes in every context — the main frame, a same-origin and a cross-site iframe, a dedicated, a shared and a
service worker — and post the results to `/report`; `harness/scaling.js` measures worker scaling. `models/` holds the
device models (`lbc/1` `model` objects) the checks start the engine with.

Run (the engine runs offscreen on fresh profiles; nothing reaches the screen):

```
python engine/build/surfaces_check.py --out <folder>
```

The check serves these files from memory on two origins (`127.0.0.1` and `localhost`, so the second iframe is
cross-site), runs the engine without a model and with the models, and compares every context with the values the
model implies (`engine/build/surfaces_expect.py`), with request headers, and with the run without a model for the
native signals. Models reach the engine over `lbc/1` `contexts.open` (as the service sends them); the full runner of
every surface with its report follows in WU-B2-15.
