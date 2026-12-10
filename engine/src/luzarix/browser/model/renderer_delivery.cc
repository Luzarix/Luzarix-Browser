// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/renderer_delivery.h"

#include "content/public/browser/render_process_host.h"
#include "ipc/ipc_channel_proxy.h"
#include "luzarix/browser/model/context_models.h"
#include "luzarix/browser/model/renderer_cores.h"
#include "luzarix/common/device_model_mojom.h"
#include "mojo/public/cpp/bindings/associated_remote.h"

namespace luzarix::model {

void DeliverToRenderer(content::RenderProcessHost* host) {
  const core::DeviceModel* model = ModelFor(host->GetBrowserContext());
  if (!model) {
    return;
  }
  IPC::ChannelProxy* channel = host->GetChannel();
  if (!channel) {
    return;
  }
  mojo::AssociatedRemote<mojom::RendererModel> renderer;
  channel->GetRemoteAssociatedInterface(&renderer);
  renderer->SetDeviceModel(ToMojom(*model));
  if (core::SurfaceOn(*model, "hardware")) {
    BindRendererCores(host, core::NavigatorHardwareConcurrency(*model));
  }
}

}  // namespace luzarix::model
