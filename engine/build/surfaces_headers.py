"""Request headers of the surfaces check: every request carries the User-Agent and Client Hints Chrome sends there
without a model, with the model's values."""

from __future__ import annotations

from surfaces_expect import sec_ch_ua
from surfaces_hardware import header_text


def header_values(exp: dict) -> dict:
    """User-Agent and every Sec-CH-UA header as the model makes them."""
    return {"user-agent": exp["user_agent"], "sec-ch-ua": sec_ch_ua(exp["brands"]), "sec-ch-ua-mobile": "?0",
            "sec-ch-ua-platform": f'"{exp["ch_platform"]}"',
            "sec-ch-ua-platform-version": f'"{exp["platform_version"]}"',
            "sec-ch-ua-full-version-list": sec_ch_ua(exp["full_version_list"]),
            "sec-ch-ua-arch": f'"{exp["architecture"]}"', "sec-ch-ua-bitness": f'"{exp["bitness"]}"',
            "accept-language": exp["accept_language"],
            "sec-ch-device-memory": header_text(exp["device_memory"]),
            "device-memory": header_text(exp["device_memory"])}


def hint_sets(run_: dict) -> dict:
    """Per (path, host name): the sorted sets of UA headers each request carried."""
    sets: dict = {}
    for request in run_["requests"]:
        if request["path"] == "/scaling.js":  # loaded only by the runs that measure worker scaling
            continue
        key = f'{request["path"]} @ {request["host"].split(":")[0]}'
        names = sorted(n for n in request["headers"]
                       if n in ("user-agent", "device-memory") or n.startswith(("sec-ch-ua", "sec-ch-device")))
        sets.setdefault(key, []).append(names)
    return {key: sorted(value) for key, value in sets.items()}


def check_headers(checks, label: str, run_: dict, stock: dict, exp: dict) -> None:
    """Every request carries the hints Chrome sends there without a model, with the model's values."""
    values = header_values(exp)
    checks.surface = "client_hints"
    for request in run_["requests"]:
        sent = {n: v for n, v in request["headers"].items() if n in values}
        checks.expect(f'{label}: {request["path"]} @ {request["host"].split(":")[0]} header values',
                      sent and all(v == values[n] for n, v in sent.items()), sent)
    mine, base = hint_sets(run_), hint_sets(stock)
    for key in sorted(set(mine) | set(base)):
        checks.expect(f"{label}: {key} hints as without a model", mine.get(key) == base.get(key),
                      [base.get(key), mine.get(key)])
