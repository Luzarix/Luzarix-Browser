"""What a device model claims for each row of docs/reference/surfaces.md, as the profile report prints it."""

from __future__ import annotations

from surfaces_hardware import navigator_device_memory

NATIVE = "not set by the model: Chrome's own on this computer"


def claims(model: dict, exp: dict) -> dict:
    device = model["device"]
    gpu = model.get("gpu") or {}
    adapter = gpu.get("webgpu") or {}
    return {
        "user_agent": {"user_agent": exp["user_agent"], "platform": exp["platform"]},
        "client_hints": {key: exp[key] for key in
                         ("brands", "platform_version", "architecture", "bitness", "full_version")},
        "hardware": {"cores": exp["hardware_concurrency"],
                     "device_memory": navigator_device_memory(device["memory_gb"])},
        "screen": {"screens": device["screens"], "window": device.get("window")},
        "timezone": {"timezone": model["timezone"]},
        "locale": {"languages": model["languages"]},
        "geolocation": model.get("geolocation") or "blocked",
        "webgl": {"set": gpu.get("id"), "vendor": exp["webgl_vendor"], "renderer": exp["webgl_renderer"]},
        "webgpu": {key: adapter.get(key, "") for key in ("vendor", "architecture", "device", "description")},
        "canvas": {"text_rendering": device.get("text_rendering"), "pixels": "exactly what was drawn (ADR 0010)"},
        "audio": device.get("audio"),
        "fonts": {"set": device.get("fonts"), "families": len(model.get("fonts") or [])},
        "voices": {"set": device.get("voices"), "voices": len((model.get("voices") or {}).get("voices", []))},
        "media_devices": device.get("media_devices"),
        "storage_quota": {"disk_gb": device.get("storage_gb"), "reported": "usage + 10 GiB, as Chrome reports it"},
        "battery": exp["battery"],
        "keyboard": {"layout": model.get("keyboard")},
        "touch": {"touch_points": device.get("touch_points", 0)},
        "media_queries": device.get("theme"),
        "timing": {"cores": exp["hardware_concurrency"]},
        "gpu_behaviour": "the reported limits are enforced and what is left out does not work",
        "webrtc": {"mode": model.get("webrtc"), "public_ips": model.get("public_ips", [])},
    }
