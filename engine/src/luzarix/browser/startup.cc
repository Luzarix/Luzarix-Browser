// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/startup.h"

#include "luzarix/browser/dev/dev_driver.h"
#include "luzarix/browser/hooks/user_agent_source.h"
#include "luzarix/browser/model/context_models.h"
#include "luzarix/browser/model/renderer_delivery.h"
#include "luzarix/browser/model/user_agent.h"

namespace luzarix {

void OnBrowserProcessStarting() {
  model::LoadHostModel();
  hooks::SetUserAgentSource(&model::UserAgentOfContext);
}

void OnBrowserStarted() {
  dev::StartDevDriverIfAsked();
}

void OnRenderProcessWillLaunch(content::RenderProcessHost* host) {
  model::DeliverToRenderer(host);
}

}  // namespace luzarix
