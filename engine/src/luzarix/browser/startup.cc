// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/startup.h"

#include "luzarix/browser/control/control_endpoint.h"
#include "luzarix/browser/dev/dev_driver.h"
#include "luzarix/browser/hooks/device_memory_source.h"
#include "luzarix/browser/hooks/user_agent_source.h"
#include "luzarix/browser/model/context_models.h"
#include "luzarix/browser/model/renderer_delivery.h"
#include "luzarix/browser/model/user_agent.h"

namespace luzarix {

void OnBrowserProcessStarting() {
  control::TakeControlEnvironment();
  model::LoadHostModel();
  hooks::SetUserAgentSource(&model::UserAgentOfContext);
  hooks::SetDeviceMemorySource(&model::DeviceMemoryOfContext);
}

void OnBrowserStarted() {
  control::StartControlEndpoint();
  dev::StartDevDriverIfAsked();
}

void OnRenderProcessWillLaunch(content::RenderProcessHost* host) {
  model::DeliverToRenderer(host);
}

}  // namespace luzarix
