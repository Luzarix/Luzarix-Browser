"""The anchored edits of `80-extensions/extension-apis.patch`: what an installed extension sees is what it sees in
Chrome. Chrome decides by its release channel which extension APIs exist; a build without Google's branding has none
and offers the unfinished ones too. The processors and the memory an extension reads are the device model's (row 3)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/80-extensions/extension-apis.patch"

SYSTEM_CPU = "extensions/browser/api/system_cpu/"
SYSTEM_MEMORY = "extensions/browser/api/system_memory/"
HARDWARE = "luzarix/browser/hooks/extension_hardware.h"


def model_answer(provider: str, info: str, hook: str) -> tuple[str, str]:
    """The edit that passes Chrome's answer through the hook before the extension gets it."""
    return (f"    Respond(WithArguments({provider}::Get()->{info}().ToValue()));\n",
            f"    base::DictValue info = {provider}::Get()->{info}().ToValue();\n"
            "    // Luzarix: the computer of the context's device model (row 3).\n"
            f"    luzarix::hooks::{hook}(browser_context(), info);\n"
            "    Respond(WithArguments(std::move(info)));\n")


EDITS = {
    "chrome/browser/extensions/chrome_extensions_browser_client.cc": [
        ("  SetCurrentChannel(chrome::GetChannel());\n",
         "  // Luzarix: the extension APIs of Chrome's stable channel.\n"
         "  SetCurrentChannel(version_info::Channel::STABLE);\n"),
    ],
    "extensions/browser/DEPS": [
        ('  "+grit/extensions_strings.h",\n',
         '  "+grit/extensions_strings.h",\n  "+luzarix/browser/hooks",\n'),
    ],
    SYSTEM_CPU + "BUILD.gn": [
        ('    "//extensions/browser/api/system_info",\n    "//extensions/common/api",\n  ]\n\n  libs = []\n',
         '    "//extensions/browser/api/system_info",\n    "//extensions/common/api",\n'
         '    "//luzarix/browser/hooks:device_values",\n  ]\n\n  libs = []\n'),
    ],
    SYSTEM_CPU + "system_cpu_api.cc": [
        include_after(SYSTEM_CPU + "system_cpu_api.h", HARDWARE),
        model_answer("CpuInfoProvider", "cpu_info", "ApplyModelProcessors"),
    ],
    SYSTEM_MEMORY + "BUILD.gn": [
        ('    "//extensions/common/api",\n  ]\n',
         '    "//extensions/common/api",\n    "//luzarix/browser/hooks:device_values",\n  ]\n'),
    ],
    SYSTEM_MEMORY + "system_memory_api.cc": [
        include_after(SYSTEM_MEMORY + "system_memory_api.h", HARDWARE),
        model_answer("MemoryInfoProvider", "memory_info", "ApplyModelMemory"),
    ],
}
