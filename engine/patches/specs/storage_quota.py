"""The anchored edits of `identity/storage-quota.patch` (row 20): the storage quota is a share of the model's disk."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/identity/storage-quota.patch"

EDITS = {
    "storage/browser/quota/quota_device_info_helper.cc": [
        include_after("storage/browser/quota/quota_device_info_helper.h", "luzarix/browser/hooks/host_disk.h"),
        ("int64_t QuotaDeviceInfoHelper::AmountOfTotalDiskSpace(\n"
         "    const base::FilePath& path) const {\n",
         "int64_t QuotaDeviceInfoHelper::AmountOfTotalDiskSpace(\n"
         "    const base::FilePath& path) const {\n"
         "  // Luzarix: the quota is a share of the device model's disk (row 20).\n"
         "  if (const auto disk = luzarix::hooks::HostDiskBytes()) {\n"
         "    return *disk;\n"
         "  }\n"),
    ],
    "storage/DEPS": [
        ('  "+crypto",\n', '  "+crypto",\n  "+luzarix/browser/hooks/host_disk.h",\n'),
    ],
    "storage/browser/BUILD.gn": [
        ('    "//base:i18n",\n    "//build:chromeos_buildflags",\n    "//components/crash/core/common:crash_key",\n',
         '    "//base:i18n",\n    "//build:chromeos_buildflags",\n    "//components/crash/core/common:crash_key",\n'
         '    "//luzarix/browser/hooks:device_values",\n'),
    ],
}
