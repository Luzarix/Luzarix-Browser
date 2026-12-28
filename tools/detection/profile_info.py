"""A one-line description of the profile a run used, from the `ProfileInfo` the service returned
(docs/reference/profile.md)."""

from __future__ import annotations


def profile_summary(info: dict) -> str:
    """"Windows 11, gpu set nvidia-..., 6 cores, 16 GB, 1920x1080, fonts windows-11/en-US" (parts the profile lacks
    are left out)."""
    profile = info.get("profile", info)
    device = profile.get("device") or {}
    system = device.get("os") or {}
    screens = device.get("screens") or [{}]
    parts = [
        " ".join(str(part) for part in (system.get("name", "").capitalize(), system.get("version")) if part),
        f"GPU set {device['gpu']['set']}" if (device.get("gpu") or {}).get("set") else "",
        f"{device['cpu']['cores']} cores" if (device.get("cpu") or {}).get("cores") else "",
        f"{device['memory_gb']} GB" if device.get("memory_gb") else "",
        f"{screens[0]['width']}x{screens[0]['height']}" if screens[0].get("width") else "",
        f"fonts {device['fonts']['set']}" if (device.get("fonts") or {}).get("set") else "",
    ]
    return ", ".join(part for part in parts if part)


def profile_id(info: dict) -> str:
    """The id in a `profiles.create` answer (`{"id": ...}` or `{"profile": {"id": ...}}`)."""
    return info["id"] if "id" in info else info["profile"]["id"]
