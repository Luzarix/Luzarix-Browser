// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/context_network.h"

#include <cstdint>

#include "base/strings/string_number_conversions.h"
#include "luzarix/network/closed_network.h"

namespace luzarix::control {

NetworkFit CheckContextNetwork(const base::DictValue* network,
                               std::string* problem) {
  const std::string* gateway =
      network ? network->FindString("gateway") : nullptr;
  if (!gateway) {
    *problem = "contexts.open needs network.gateway";
    return NetworkFit::kRefused;
  }
  std::string ip;
  uint16_t port = 0;
  if (!luzarix::network::GatewayEndpoint(&ip, &port)) {
#if defined(OFFICIAL_BUILD)
    *problem = "this host has no gateway: per-context networks arrive later";
    return NetworkFit::kRefused;
#else
    return NetworkFit::kDevelopmentDirect;
#endif
  }
  if (*gateway != ip + ":" + base::NumberToString(port)) {
    *problem = "the context's gateway is not this host's gateway";
    return NetworkFit::kRefused;
  }
  return NetworkFit::kSame;
}

}  // namespace luzarix::control
