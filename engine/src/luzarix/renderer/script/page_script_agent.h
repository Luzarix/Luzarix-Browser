// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_SCRIPT_PAGE_SCRIPT_AGENT_H_
#define LUZARIX_RENDERER_SCRIPT_PAGE_SCRIPT_AGENT_H_

#include <string>

#include "content/public/renderer/render_frame_observer.h"
#include "luzarix/common/mojom/page_script.mojom.h"
#include "mojo/public/cpp/bindings/associated_receiver_set.h"
#include "mojo/public/cpp/bindings/pending_associated_receiver.h"

namespace luzarix::renderer {

// Runs the program's scripts in one render frame. Lives as long as its frame.
class PageScriptAgent : public content::RenderFrameObserver,
                        public mojom::PageScript {
 public:
  explicit PageScriptAgent(content::RenderFrame* render_frame);
  PageScriptAgent(const PageScriptAgent&) = delete;
  PageScriptAgent& operator=(const PageScriptAgent&) = delete;
  ~PageScriptAgent() override;

 private:
  void Bind(mojo::PendingAssociatedReceiver<mojom::PageScript> receiver);

  // content::RenderFrameObserver:
  void OnDestruct() override;

  // mojom::PageScript:
  void Evaluate(const std::string& expression,
                mojom::ScriptWorld world,
                bool await_promise,
                EvaluateCallback callback) override;

  mojo::AssociatedReceiverSet<mojom::PageScript> receivers_;
};

}  // namespace luzarix::renderer

#endif  // LUZARIX_RENDERER_SCRIPT_PAGE_SCRIPT_AGENT_H_
