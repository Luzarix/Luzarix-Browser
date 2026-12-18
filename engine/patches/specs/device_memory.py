"""The anchored edits of `identity/device-memory.patch` (row 3): `navigator.deviceMemory`, the worker heap limit and
the Device-Memory client hints of navigations (browser) and of subresource requests (renderer) follow the model."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/identity/device-memory.patch"

MODEL_MEMORY = "luzarix::fingerprint::DeviceMemory().value_or(\n"


def subresource_hint(name: str) -> tuple[str, str]:
    """The renderer's Device-Memory header `name` of a subresource request, from the model."""
    anchor = (f"        http_names::{name},\n"
              "        AtomicString(String::Number(\n"
              "            ApproximatedDeviceMemory::GetApproximatedDeviceMemory())));\n")
    return anchor, (f"        http_names::{name},\n"
                    "        // Luzarix: the memory of the device model (row 3).\n"
                    "        AtomicString(String::Number(" + MODEL_MEMORY +
                    "            ApproximatedDeviceMemory::GetApproximatedDeviceMemory()))));\n")


EDITS = {
    "third_party/blink/renderer/core/frame/navigator_device_memory.cc": [
        include_after("third_party/blink/renderer/core/frame/navigator_device_memory.h",
                      "luzarix/renderer/fingerprint/identity/hardware.h"),
        ("float NavigatorDeviceMemory::deviceMemory() const {\n",
         "float NavigatorDeviceMemory::deviceMemory() const {\n"
         "  // Luzarix: the memory of the device model (row 3).\n"
         "  if (std::optional<float> memory = luzarix::fingerprint::DeviceMemory()) {\n"
         "    return *memory;\n"
         "  }\n"),
    ],
    "third_party/blink/renderer/core/workers/worker_backing_thread.cc": [
        include_after("third_party/blink/renderer/core/workers/worker_backing_thread.h",
                      "luzarix/renderer/fingerprint/identity/heap_limit.h"),
        ("void AddWorkerIsolate(v8::Isolate* isolate) {\n",
         "void AddWorkerIsolate(v8::Isolate* isolate) {\n"
         "  // Luzarix: the worker's heap limit follows the model's memory (row 3).\n"
         "  luzarix::fingerprint::LimitHeapToModel(isolate);\n"),
    ],
    "content/browser/client_hints/client_hints.cc": [
        include_after("content/browser/client_hints/client_hints.h", "luzarix/browser/hooks/device_memory_source.h"),
        ("void AddDeviceMemoryHeader(net::HttpRequestHeaders* headers,\n"
         "                           bool use_deprecated_version = false) {\n",
         "void AddDeviceMemoryHeader(net::HttpRequestHeaders* headers,\n"
         "                           BrowserContext* context,\n"
         "                           bool use_deprecated_version = false) {\n"),
        ("  const float device_memory =\n"
         "      blink::ApproximatedDeviceMemory::GetApproximatedDeviceMemory();\n",
         "  // Luzarix: the memory of the context's device model (row 3).\n"
         "  const float device_memory =\n"
         "      luzarix::hooks::DeviceMemoryFor(context).value_or(\n"
         "          blink::ApproximatedDeviceMemory::GetApproximatedDeviceMemory());\n"),
        ("    AddDeviceMemoryHeader(headers, /*use_deprecated_version*/ true);\n",
         "    AddDeviceMemoryHeader(headers, context, /*use_deprecated_version*/ true);\n"),
        ("    AddDeviceMemoryHeader(headers);\n", "    AddDeviceMemoryHeader(headers, context);\n"),
    ],
    "third_party/blink/renderer/core/loader/frame_fetch_context.cc": [
        include_after("third_party/blink/renderer/core/loader/frame_fetch_context.h",
                      "luzarix/renderer/fingerprint/identity/hardware.h"),
        subresource_hint("kDeviceMemory_DEPRECATED"),
        subresource_hint("kDeviceMemory"),
    ],
}
