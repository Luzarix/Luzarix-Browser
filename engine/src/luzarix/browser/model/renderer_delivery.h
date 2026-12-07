// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_MODEL_RENDERER_DELIVERY_H_
#define LUZARIX_BROWSER_MODEL_RENDERER_DELIVERY_H_

namespace content {
class RenderProcessHost;
}

namespace luzarix::model {

// Sends the device model of |host|'s browser context to the renderer
// process, over its channel-associated luzarix.mojom.RendererModel. Called
// when the process is about to launch: the message travels on the IPC channel
// ahead of every request to create a frame or a worker there.
void DeliverToRenderer(content::RenderProcessHost* host);

}  // namespace luzarix::model

#endif  // LUZARIX_BROWSER_MODEL_RENDERER_DELIVERY_H_
