"""Dedicated video memory of the GPU a collector run used, in MiB.

A page cannot read it, so the runner asks the OS. Windows: DXGI (`IDXGIAdapter1::GetDesc1`, field
`DedicatedVideoMemory`, 64-bit; WMI `AdapterRAM` is a 32-bit field and stops at 4 GiB). The adapter is the one whose
PCI device id the ANGLE renderer string names (`ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 (0x00002184) Direct3D11 ...)`).
macOS: `system_profiler SPDisplaysDataType` when the adapter has its own memory (Apple silicon shares the system's, so
nothing is reported). The value is left unset when it cannot be told.

Usage: python tools/collector/video_memory.py [--renderer "<UNMASKED_RENDERER_WEBGL>"]
       (without a renderer: lists every adapter DXGI knows)
"""

from __future__ import annotations

import argparse
import ctypes
import json
import re
import subprocess
import sys
from ctypes import wintypes

MIB = 1 << 20
DXGI_ERROR_NOT_FOUND = 0x887A0002
VENDOR_IDS = {"nvidia": 0x10DE, "amd": 0x1002, "ati": 0x1002, "intel": 0x8086}
DEVICE_ID = re.compile(r"\(0x([0-9a-fA-F]{4,8})\)")
MAC_AMOUNT = re.compile(r"(\d+(?:\.\d+)?)\s*(GB|MB)", re.IGNORECASE)

# vtable slots: IUnknown 0-2 (Release = 2), IDXGIObject 3-6, IDXGIFactory 7-11, IDXGIFactory1::EnumAdapters1 = 12;
# IDXGIAdapter 7-9, IDXGIAdapter1::GetDesc1 = 10.
RELEASE, ENUM_ADAPTERS1, GET_DESC1 = 2, 12, 10


class Guid(ctypes.Structure):
    _fields_ = [("data1", ctypes.c_uint32), ("data2", ctypes.c_uint16), ("data3", ctypes.c_uint16),
                ("data4", ctypes.c_ubyte * 8)]


class AdapterDesc1(ctypes.Structure):
    _fields_ = [("description", ctypes.c_wchar * 128), ("vendor_id", ctypes.c_uint32),
                ("device_id", ctypes.c_uint32), ("sub_sys_id", ctypes.c_uint32), ("revision", ctypes.c_uint32),
                ("dedicated_video_memory", ctypes.c_size_t), ("dedicated_system_memory", ctypes.c_size_t),
                ("shared_system_memory", ctypes.c_size_t), ("luid_low", ctypes.c_uint32),
                ("luid_high", ctypes.c_int32), ("flags", ctypes.c_uint32)]


# IID_IDXGIFactory1 = {770aae78-f26f-4dba-a829-253c83d1b387}
IID_FACTORY1 = Guid(0x770AAE78, 0xF26F, 0x4DBA, (ctypes.c_ubyte * 8)(0xA8, 0x29, 0x25, 0x3C, 0x83, 0xD1, 0xB3, 0x87))


def com_method(pointer: ctypes.c_void_p, slot: int, *argtypes):
    """The method at a vtable slot of a COM object, as a callable taking the object first."""
    table = ctypes.cast(pointer, ctypes.POINTER(ctypes.POINTER(ctypes.c_void_p))).contents
    return ctypes.WINFUNCTYPE(ctypes.c_uint32, ctypes.c_void_p, *argtypes)(table[slot])


def check(result: int, call: str) -> None:
    if result != 0:
        raise OSError(f"{call} failed: 0x{result:08X}")


def dxgi_adapters() -> list[dict]:
    """Every adapter DXGI lists: name, PCI vendor and device ids, dedicated video memory in MiB."""
    factory = ctypes.c_void_p()
    check(ctypes.windll.dxgi.CreateDXGIFactory1(ctypes.byref(IID_FACTORY1), ctypes.byref(factory)) & 0xFFFFFFFF,
          "CreateDXGIFactory1")
    adapters: list[dict] = []
    try:
        enum = com_method(factory, ENUM_ADAPTERS1, wintypes.UINT, ctypes.POINTER(ctypes.c_void_p))
        for index in range(64):
            adapter = ctypes.c_void_p()
            result = enum(factory, index, ctypes.byref(adapter))
            if result == DXGI_ERROR_NOT_FOUND:
                break
            check(result, "EnumAdapters1")
            desc = AdapterDesc1()
            check(com_method(adapter, GET_DESC1, ctypes.POINTER(AdapterDesc1))(adapter, ctypes.byref(desc)), "GetDesc1")
            com_method(adapter, RELEASE)(adapter)
            adapters.append({"name": desc.description, "vendor_id": desc.vendor_id, "device_id": desc.device_id,
                             "vram_mb": desc.dedicated_video_memory // MIB})
    finally:
        com_method(factory, RELEASE)(factory)
    return adapters


def renderer_ids(renderer: str) -> tuple[int | None, int | None]:
    """The PCI vendor and device ids an ANGLE renderer string names (`None` for what it does not say)."""
    device = DEVICE_ID.search(renderer)
    vendor = re.match(r"ANGLE \((\w+)", renderer)
    return (VENDOR_IDS.get(vendor.group(1).lower()) if vendor else None,
            int(device.group(1), 16) if device else None)


def windows_memory(renderer: str) -> int | None:
    vendor, device = renderer_ids(renderer)
    if device is None:
        return None
    sizes = [a["vram_mb"] for a in dxgi_adapters()
             if a["device_id"] == device and vendor in (None, a["vendor_id"]) and a["vram_mb"] > 0]
    return max(sizes, default=None)


def mac_amount_mib(text: str) -> int | None:
    """`8 GB` / `1536 MB` of `system_profiler` in MiB."""
    found = MAC_AMOUNT.search(text)
    if not found:
        return None
    value = float(found.group(1))
    return int(value * (1024 if found.group(2).upper() == "GB" else 1))


def mac_memory(renderer: str) -> int | None:
    out = subprocess.run(["system_profiler", "SPDisplaysDataType", "-json"], capture_output=True, text=True,
                         check=False).stdout
    cards = json.loads(out or "{}").get("SPDisplaysDataType", [])
    for card in cards:
        model = card.get("sppci_model", "")
        if model and model.lower() in renderer.lower() and "spdisplays_vram" in card:
            return mac_amount_mib(card["spdisplays_vram"])
    return None


def dedicated_video_memory_mb(renderer: str) -> int | None:
    """Dedicated video memory in MiB of the GPU the renderer string names, or `None` when it cannot be told."""
    try:
        if sys.platform == "win32":
            return windows_memory(renderer)
        if sys.platform == "darwin":
            return mac_memory(renderer)
    except (OSError, ValueError, json.JSONDecodeError):
        pass
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--renderer", help="UNMASKED_RENDERER_WEBGL of a collector result")
    args = parser.parse_args()
    if args.renderer:
        print(dedicated_video_memory_mb(args.renderer))
        return 0
    if sys.platform != "win32":
        print("listing adapters needs Windows; pass --renderer")
        return 1
    for adapter in dxgi_adapters():
        print(f"{adapter['name']}: vendor 0x{adapter['vendor_id']:04X} device 0x{adapter['device_id']:08X} "
              f"{adapter['vram_mb']} MiB")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
