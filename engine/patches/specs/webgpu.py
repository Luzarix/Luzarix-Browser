"""The anchored edits of `graphics/webgpu.patch` (rows 9 and 34): the WebGPU adapter's info, features and limits
follow the model's GPU set, never above the real adapter; a device cannot require more than the adapter reports, nor
a feature it does not list; a set without an adapter makes requestAdapter() resolve null. Reading points of Fury
0032 (BSD-3-Clause)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/graphics/webgpu.patch"

WEBGPU = "third_party/blink/renderer/modules/webgpu/"
OURS = "luzarix/renderer/fingerprint/graphics/webgpu_adapter.h"


def macro(lines: list[str], ends: bool = False) -> str:
    """Lines of a multi-line macro, padded to column 78 and continued; the last one plain when the macro `ends`."""
    continued = lines[:-1] if ends else lines
    return "".join(f"{line:<78}\\\n" for line in continued) + (lines[-1] + "\n" if ends else "")


EDITS = {
    WEBGPU + "gpu_adapter.cc": [
        include_after(WEBGPU + "gpu_adapter.h", OURS),
        ("    if (feature_name_enum_optional) {\n",
         "    // Luzarix: only the features of the device model's GPU set (rows 9,\n"
         "    // 34); a feature left out cannot be required either.\n"
         "    if (feature_name_enum_optional &&\n"
         "        luzarix::fingerprint::WebGpuFeatureOn(\n"
         "            V8GPUFeatureName(feature_name_enum_optional.value()).AsCStr())) {\n"),
        ("  info_ = CreateAdapterInfoForAdapter();\n",
         "  // Luzarix: the adapter of the device model's GPU set (row 9).\n"
         "  if (const std::optional<luzarix::fingerprint::WebGpuAdapterStrings> claimed =\n"
         "          luzarix::fingerprint::WebGpuAdapterInfo(adapter_type_ ==\n"
         "                                                  wgpu::AdapterType::CPU)) {\n"
         "    vendor_ = String::FromUtf8(claimed->vendor);\n"
         "    architecture_ = String::FromUtf8(claimed->architecture);\n"
         "    device_ = String::FromUtf8(claimed->device);\n"
         "    description_ = String::FromUtf8(claimed->description);\n"
         "  }\n"
         "  info_ = CreateAdapterInfoForAdapter();\n"),
    ],
    WEBGPU + "gpu_supported_limits.cc": [
        include_after(WEBGPU + "gpu_supported_limits.h", OURS),
        ("GPUSupportedLimits::GPUSupportedLimits(const ComboLimits& limits) {\n"
         "  limits.UnlinkedCopyTo(&limits_);\n",
         "GPUSupportedLimits::GPUSupportedLimits(const ComboLimits& limits) {\n"
         "  limits.UnlinkedCopyTo(&limits_);\n"
         "  // Luzarix: the limits of the device model's GPU set, never above the real\n"
         "  // ones (rows 9, 34).\n"
         + macro(["#define LUZARIX_LIMIT(name)",
                  "  limits_.name = static_cast<decltype(limits_.name)>(",
                  "      luzarix::fingerprint::WebGpuLimit(#name, limits_.name));"], ends=True) +
         "  SUPPORTED_LIMITS(LUZARIX_LIMIT)\n"
         "#undef LUZARIX_LIMIT\n"),
        ("    out->name = value.ValueOrDie();" + " " * 43 + "\\\n",
         macro(["    /* Luzarix: no more than the device model's GPU set (row 34). */",
                "    if (const std::optional<std::string> refusal =",
                "            luzarix::fingerprint::WebGpuLimitRefusal(#name,",
                "                                                     value.ValueOrDie())) {",
                "      resolver->RejectWithDOMException(DOMExceptionCode::kOperationError,",
                "                                       String::FromUtf8(*refusal));",
                "      return false;",
                "    }"]) +
         "    out->name = value.ValueOrDie();" + " " * 43 + "\\\n"),
    ],
    WEBGPU + "gpu.cc": [
        include_after(WEBGPU + "gpu.h", OURS),
        ("  auto promise = resolver->Promise();\n"
         "  RequestAdapterImpl(script_state, options, resolver);\n",
         "  auto promise = resolver->Promise();\n"
         "  // Luzarix: the device model's GPU set has no WebGPU adapter (row 9).\n"
         "  if (luzarix::fingerprint::WebGpuAdapterHidden()) {\n"
         "    resolver->Resolve(static_cast<GPUAdapter*>(nullptr));\n"
         "    return promise;\n"
         "  }\n"
         "  RequestAdapterImpl(script_state, options, resolver);\n"),
    ],
    WEBGPU + "BUILD.gn": [
        ('    "//gpu/command_buffer/client:webgpu_interface",\n    "//services/metrics/public/cpp:ukm_builders",\n',
         '    "//gpu/command_buffer/client:webgpu_interface",\n    "//luzarix/renderer/fingerprint",\n'
         '    "//services/metrics/public/cpp:ukm_builders",\n'),
    ],
}
