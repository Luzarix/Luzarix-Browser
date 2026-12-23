"""Rows 19, 26, 27, 28: surfaces that stay Chrome's own with any model — Network Information measured through the
gateway and rounded by Chrome, the permission defaults of a fresh profile, the standard PDF plugin list, no automation
trace — and the checks of a run against Chrome's values. Used by `surfaces_check.py`."""

from __future__ import annotations

from surfaces_run import CONTEXTS, results

# permissions.query() of a fresh Chrome profile on a secure origin, and Notification.permission ("default" is the
# Notification API's word for "prompt").
CHROME_PERMISSIONS = {"geolocation": "prompt", "notifications": "prompt", "camera": "prompt", "microphone": "prompt",
                      "clipboard-read": "prompt", "persistent-storage": "prompt", "midi": "prompt",
                      "background-sync": "granted", "local-fonts": "prompt", "notification_permission": "default"}
# The spec'd, hard-coded list Chrome reports while its PDF viewer is on (Blink's DOMPluginArray).
CHROME_PLUGINS = {"names": ["PDF Viewer", "Chrome PDF Viewer", "Chromium PDF Viewer", "Microsoft Edge PDF Viewer",
                            "WebKit built-in PDF"],
                  "mime_types": ["application/pdf", "text/pdf"], "pdf_viewer": True}
# Object.keys(window.chrome) of a page with no extension talking to it.
CHROME_OBJECT_KEYS = ["app", "csi", "loadTimes"]
EFFECTIVE_TYPES = {"slow-2g", "2g", "3g", "4g"}
# Chrome's rounding (Blink's NetworkStateNotifier): RTT in steps of 50 ms up to 3 s, downlink in steps of 50 kbit/s
# up to 10 Mbit/s.
RTT_STEP_MS, MAX_RTT_MS = 50, 3000
DOWNLINK_STEP_KBPS, MAX_DOWNLINK_MBPS = 50, 10


def network_information_ok(value: dict | None) -> bool:
    """navigator.connection as desktop Chrome reports it: rounded values, no data saver, no connection type."""
    if not isinstance(value, dict):
        return False
    rtt, downlink = value.get("rtt"), value.get("downlink")
    if not isinstance(rtt, int) or not isinstance(downlink, (int, float)):
        return False
    return (value.get("effective_type") in EFFECTIVE_TYPES and rtt % RTT_STEP_MS == 0 and 0 <= rtt <= MAX_RTT_MS and
            0 <= downlink <= MAX_DOWNLINK_MBPS and round(downlink * 1000) % DOWNLINK_STEP_KBPS == 0 and
            value.get("save_data") is False and value.get("type") is None and value.get("downlink_max") is None)


def check_chrome_values(checks, label: str, run_: dict) -> None:
    """Chrome's own values of rows 19 and 26-28 in a run with a model."""
    for context in CONTEXTS:
        value = results(run_, context).get("network_information")
        checks.surface = "network_information"
        checks.expect(f"{label}: {context} network information as Chrome rounds it", network_information_ok(value),
                      value)
    main = results(run_, "main")
    checks.surface = "permissions"
    checks.expect(f"{label}: main permission defaults of Chrome", main.get("permissions") == CHROME_PERMISSIONS,
                  main.get("permissions"))
    checks.surface = "plugins"
    checks.expect(f"{label}: main plugins of Chrome", main.get("plugins") == CHROME_PLUGINS, main.get("plugins"))
    defaults = {context: results(run_, context).get("chrome_defaults") or {} for context in ("main", "iframe-cross")}
    checks.surface = "chrome_defaults"
    checks.expect(f"{label}: another site's frame has its cookies", defaults["iframe-cross"].get("cookies") is True and
                  defaults["iframe-cross"].get("storage_access") is True, defaults)
    checks.expect(f"{label}: no app for an unknown payment method", defaults["main"].get("pays") is False, defaults)
    automation = main.get("automation_signals") or {}
    checks.surface = "automation_signals"
    checks.expect(f"{label}: main window.chrome and no automation keys",
                  automation.get("chrome_keys") == CHROME_OBJECT_KEYS and automation.get("cdc_keys") == [] and
                  automation.get("webdriver") is False, automation)
