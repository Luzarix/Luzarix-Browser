// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CDP_CONNECTIONS_H_
#define LUZARIX_BROWSER_CONTROL_CDP_CONNECTIONS_H_

#include <cstdint>
#include <string>
#include <string_view>

#include "base/containers/span.h"
#include "base/memory/scoped_refptr.h"
#include "base/values.h"
#include "content/public/browser/devtools_agent_host_client.h"
#include "luzarix/browser/control/context_registry.h"

namespace content {
class DevToolsAgentHost;
}

namespace luzarix::control {

// One client of the DevTools protocol (Playwright, Puppeteer), attached to the
// browser target as Chrome's own debugging pipe is. The engine listens on no
// port and gets no debugging switch: the service keeps the client's WebSocket
// and passes its messages over the control channel.
class CdpConnection : public content::DevToolsAgentHostClient {
 public:
  CdpConnection(std::string id, RpcEventCallback emit);
  CdpConnection(const CdpConnection&) = delete;
  CdpConnection& operator=(const CdpConnection&) = delete;
  ~CdpConnection() override;

  // A message of the client, or a part of it when |more| follows.
  void Receive(std::string_view part, bool more);

  // content::DevToolsAgentHostClient:
  void DispatchProtocolMessage(content::DevToolsAgentHost* agent_host,
                               base::span<const uint8_t> message) override;
  void AgentHostClosed(content::DevToolsAgentHost* agent_host) override;
  bool AllowUnsafeOperations() override;
  std::string GetTypeForMetrics() override;

 private:
  const std::string id_;
  const RpcEventCallback emit_;
  scoped_refptr<content::DevToolsAgentHost> browser_;
  std::string incoming_;
};

// Whether |method| is one of `cdp.open`, `cdp.send`, `cdp.close`.
bool IsCdpMethod(std::string_view method);

// Handles the methods; the client's answers go out as `cdp.message`, a
// connection the browser ended as `cdp.closed`.
void DispatchCdpMethod(ContextRegistry& registry,
                       std::string_view method,
                       const base::DictValue& params,
                       RpcReplyCallback reply,
                       RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CDP_CONNECTIONS_H_
