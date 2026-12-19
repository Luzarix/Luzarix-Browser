"""The anchored edits of `media/media-devices.patch` (row 15): enumerateDevices() and device change events give a page
at most as many devices of each kind as the device model has. Both lists are made in MediaDevicesManager (IO thread)
for a frame; the frame's renderer process names its browser context."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/media/media-devices.patch"

EDITS = {
    "content/browser/renderer_host/media/media_devices_manager.cc": [
        include_after("content/browser/renderer_host/media/media_devices_manager.h",
                      "luzarix/browser/hooks/media_devices_limit.h"),
        ("  GetAudioInputCapabilities(request_id, video_input_capabilities_requested,\n",
         "  // Luzarix: as many devices of each kind as the device model has (row 15).\n"
         "  luzarix::hooks::LimitMediaDevices(\n"
         "      render_frame_host_id.child_id.GetUnsafeValue(), translation);\n"
         "\n"
         "  GetAudioInputCapabilities(request_id, video_input_capabilities_requested,\n"),
        ("  request.listener_->OnDevicesChanged(\n"
         "      type,\n"
         "      TranslateMediaDeviceInfoArray(has_permission, salt_and_origin,\n"
         "                                    enumeration[static_cast<size_t>(type)]));\n",
         "  blink::WebMediaDeviceInfoArray devices = TranslateMediaDeviceInfoArray(\n"
         "      has_permission, salt_and_origin, enumeration[static_cast<size_t>(type)]);\n"
         "  // Luzarix: as many devices of this kind as the device model has (row 15).\n"
         "  luzarix::hooks::LimitMediaDevicesOfType(\n"
         "      request.render_frame_host_id.child_id.GetUnsafeValue(),\n"
         "      static_cast<size_t>(type), devices);\n"
         "  request.listener_->OnDevicesChanged(type, devices);\n"),
    ],
}
