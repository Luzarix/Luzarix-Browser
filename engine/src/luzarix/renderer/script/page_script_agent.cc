// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/script/page_script_agent.h"

#include <utility>

#include "base/functional/bind.h"
#include "content/public/common/isolated_world_ids.h"
#include "content/public/renderer/render_frame.h"
#include "luzarix/renderer/script/script_run.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_registry.h"
#include "third_party/blink/public/platform/scheduler/web_agent_group_scheduler.h"
#include "third_party/blink/public/web/web_local_frame.h"
#include "v8/include/v8-context.h"
#include "v8/include/v8-local-handle.h"

namespace luzarix::renderer {

namespace {

// ISOLATED_WORLD_ID_CHROME_INTERNAL of Chrome: the world nobody gives an
// origin or a policy of its own (the first one is the translator's).
constexpr int kProgramWorld = content::ISOLATED_WORLD_ID_CONTENT_END + 3;

}  // namespace

PageScriptAgent::PageScriptAgent(content::RenderFrame* render_frame)
    : content::RenderFrameObserver(render_frame) {
  render_frame->GetAssociatedInterfaceRegistry()
      ->AddInterface<mojom::PageScript>(
          base::BindRepeating(&PageScriptAgent::Bind, base::Unretained(this)));
}

PageScriptAgent::~PageScriptAgent() = default;

void PageScriptAgent::Bind(
    mojo::PendingAssociatedReceiver<mojom::PageScript> receiver) {
  receivers_.Add(this, std::move(receiver));
}

void PageScriptAgent::OnDestruct() {
  delete this;
}

void PageScriptAgent::Evaluate(const std::string& expression,
                               mojom::ScriptWorld world,
                               bool await_promise,
                               EvaluateCallback callback) {
  blink::WebLocalFrame* frame = render_frame()->GetWebFrame();
  v8::Isolate* isolate = frame->GetAgentGroupScheduler()->Isolate();
  const v8::HandleScope handles(isolate);
  const v8::Local<v8::Context> context =
      world == mojom::ScriptWorld::kMain
          ? frame->MainWorldScriptContext()
          : frame->GetScriptContextFromWorldId(isolate, kProgramWorld);
  // The script may take this frame away, and the agent with it.
  RunScript(isolate, context, expression, await_promise, std::move(callback));
}

}  // namespace luzarix::renderer
