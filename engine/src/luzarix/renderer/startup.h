// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_STARTUP_H_
#define LUZARIX_RENDERER_STARTUP_H_

namespace luzarix::renderer {

// The renderer's main thread has started
// (ChromeContentRendererClient::RenderThreadStarted): the device model
// receiver joins the render thread, for the life of the process.
void OnRenderThreadStarted();

}  // namespace luzarix::renderer

#endif  // LUZARIX_RENDERER_STARTUP_H_
