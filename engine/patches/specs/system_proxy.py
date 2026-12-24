"""The anchored edits of `30-network/system-proxy.patch`: behind a gateway the proxy settings of this computer (its
proxy, a PAC file, WPAD) are not asked."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/30-network/system-proxy.patch"

EDITS = {
    "chrome/browser/net/proxy_service_factory.cc": [
        include_after("content/public/browser/browser_thread.h", "luzarix/browser/hooks/system_proxy.h"),
        ("  base_service = net::ProxyConfigService::CreateSystemProxyConfigService(\n"
         "      base::SingleThreadTaskRunner::GetCurrentDefault());\n",
         "  // Luzarix: behind a gateway this computer's settings are not asked.\n"
         "  base_service = luzarix::hooks::ProxySettingsBehindGateway();\n"
         "  if (!base_service) {\n"
         "    base_service = net::ProxyConfigService::CreateSystemProxyConfigService(\n"
         "        base::SingleThreadTaskRunner::GetCurrentDefault());\n"
         "  }\n"),
    ],
    "chrome/browser/net/BUILD.gn": [
        ('    "//crypto",\n    "//sandbox/policy",\n',
         '    "//crypto",\n    "//luzarix/browser/hooks:system_proxy",\n    "//sandbox/policy",\n'),
    ],
}
