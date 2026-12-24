// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_SYSTEM_PROXY_H_
#define LUZARIX_BROWSER_HOOKS_SYSTEM_PROXY_H_

#include <memory>

namespace net {
class ProxyConfigService;
}

namespace luzarix::hooks {

// What stands in for the proxy settings of this computer (its proxy, a PAC
// file, WPAD) behind a gateway: none at all. The way out is the gateway's;
// through the profile's proxy the computer's one would be looked for at the
// wrong place, and asking for it tells the local network about the browser.
// Null without a gateway. Chrome's preferences (the command line, a policy, an
// extension) still come before it.
std::unique_ptr<net::ProxyConfigService> ProxySettingsBehindGateway();

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_SYSTEM_PROXY_H_
