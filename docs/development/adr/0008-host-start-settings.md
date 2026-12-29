# 0008 — What a host needs before its first context comes with its start

- Status: accepted
- Date: 2026-12-10

## Context

`lbc/1` carries a profile's model, data key, network route and settings in `contexts.open` (docs/reference/control.md). Three
things in Chromium are decided before the browser process can answer any message on the control channel:

- the **network**: the network service process starts while the browser starts (the system network context) and
  takes the gateway, its token, the transparent mode and the DNS endpoint (ADR 0006) when it starts;
- the **window mode**: the screen implementation and the window classes are picked when the first screen object is
  made (ADR 0002);
- the **user data folder**: Chrome loads a start profile from it and hands a second start over to the browser that
  already runs on it.

ADR 0007 keeps model values off the command line (other programs can read it). The control channel's own name and
token already come in the environment.

## Decision

- The service starts each host with what it needs before any context, all known before the launch:
  - its own user data folder `--user-data-dir=<data>/host-data/<profile id>` (never the profile's folder: the profile is
    opened as `<user-data>/Default` once its model and key are registered),
  - the profile's window mode `--luzarix-window=offscreen|visible` (no fingerprint value), and for a visible one the scale
    of the model's screen, `--force-device-scale-factor` (ADR 0022),
  - the browser's interface language: `intl.app_locale` in the host folder's `Local State`, written before the start
    (Chrome's locale for the model's first language, `de-DE` → `de`; it is the default of `Intl`, and Chrome's own words
    — file chooser, form controls — show it),
  - the profile's network route in the environment, like the control channel: `LUZARIX_GATEWAY` (the host's gateway
    listener), `LUZARIX_GATEWAY_TOKEN` (the route's SOCKS5 user name), `LUZARIX_GATEWAY_MODE=transparent`,
    `LUZARIX_GATEWAY_DNS` (the route's DNS endpoint).
- `contexts.open` still carries the network route; the engine refuses a context whose gateway is not the host's. An
  official engine with no gateway at all refuses every context: a profile never reaches the internet directly.
- Model values (screen, refresh rate and every other surface) still come only with `contexts.open`; the first
  context's screen becomes an offscreen host's screen before any window exists.

## Consequences

- An isolated host (ADR 0004) works end to end through the service now, with HTTP/3 like a real Chrome.
- A pooled host needs a route per context: a per-network-context socket factory and resolver (with the
  pooled prerequisites of ADR 0004). Until then a pooled host serves only contexts of one route.
- The route's token sits in the environment of the host's processes, as the control channel's token does; both are
  per run and loopback-only.
