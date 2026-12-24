// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/system_proxy.h"

#include "luzarix/network/closed_network.h"
#include "net/proxy_resolution/proxy_config_service_fixed.h"
#include "net/proxy_resolution/proxy_config_with_annotation.h"

namespace luzarix::hooks {

std::unique_ptr<net::ProxyConfigService> ProxySettingsBehindGateway() {
  if (!network::HasGateway()) {
    return nullptr;
  }
  return std::make_unique<net::ProxyConfigServiceFixed>(
      net::ProxyConfigWithAnnotation::CreateDirect());
}

}  // namespace luzarix::hooks
