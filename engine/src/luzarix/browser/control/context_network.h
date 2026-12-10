// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CONTEXT_NETWORK_H_
#define LUZARIX_BROWSER_CONTROL_CONTEXT_NETWORK_H_

#include <string>

#include "base/values.h"

namespace luzarix::control {

enum class NetworkFit {
  // The context names the gateway this host already uses.
  kSame,
  // A development host without a gateway: the context runs on the direct
  // network and the service is told so.
  kDevelopmentDirect,
  // The context cannot run here; |problem| says why.
  kRefused,
};

// Whether this host can honour a context's lbc/1 `network` ({gateway, token}).
// Until contexts get their own network (WU-B3-08) the network is the host's,
// set at start (LUZARIX_GATEWAY): a context must name the same gateway. An
// official host without a gateway refuses every context, so a profile never
// leaves the computer without its route.
NetworkFit CheckContextNetwork(const base::DictValue* network,
                               std::string* problem);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CONTEXT_NETWORK_H_
