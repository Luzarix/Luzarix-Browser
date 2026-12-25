// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_STARTUP_H_
#define LUZARIX_RENDERER_STARTUP_H_

namespace content {
class RenderFrame;
}

namespace luzarix::renderer {

// The renderer's main thread has started
// (ChromeContentRendererClient::RenderThreadStarted): the device model
// receiver joins the render thread, for the life of the process.
void OnRenderThreadStarted();

// A render frame was created (ChromeContentRendererClient::RenderFrameCreated):
// the tracer's helper, the runner of the program's scripts and the watch of its
// heap join it, for the life of the frame.
void OnRenderFrameCreated(content::RenderFrame* render_frame);

}  // namespace luzarix::renderer

#endif  // LUZARIX_RENDERER_STARTUP_H_
