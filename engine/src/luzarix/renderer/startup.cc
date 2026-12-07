// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/startup.h"

#include "base/no_destructor.h"
#include "content/public/renderer/render_thread.h"
#include "luzarix/renderer/model_receiver.h"

namespace luzarix::renderer {

void OnRenderThreadStarted() {
  static base::NoDestructor<ModelReceiver> receiver;
  content::RenderThread::Get()->AddObserver(receiver.get());
}

}  // namespace luzarix::renderer
