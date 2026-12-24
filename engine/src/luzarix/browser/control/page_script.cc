// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_script.h"

#include <utility>

#include "base/functional/bind.h"
#include "base/timer/timer.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "content/public/browser/web_contents_observer.h"
#include "luzarix/common/mojom/page_script.mojom.h"
#include "mojo/public/cpp/bindings/associated_remote.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_provider.h"

namespace luzarix::control {

namespace {

base::DictValue ErrorResult(std::string message) {
  return base::DictValue()
      .Set("value", base::Value())
      .Set("type", "undefined")
      .Set("exception", std::move(message));
}

// One script on its way through a page; deletes itself with the answer.
class EvalJob : public content::WebContentsObserver {
 public:
  EvalJob(content::WebContents* contents,
          base::OnceCallback<void(base::DictValue)> done)
      : content::WebContentsObserver(contents), done_(std::move(done)) {}

  void Start(content::RenderFrameHost& frame,
             const std::string& expression,
             mojom::ScriptWorld world,
             bool await_promise,
             base::TimeDelta timeout) {
    frame.GetRemoteAssociatedInterfaces()->GetInterface(&script_);
    // The timer and the pipe are this job's own.
    script_.set_disconnect_handler(base::BindOnce(
        &EvalJob::Fail, base::Unretained(this), "The page is gone"));
    deadline_.Start(FROM_HERE, timeout,
                    base::BindOnce(&EvalJob::Fail, base::Unretained(this),
                                   "Evaluation timed out"));
    script_->Evaluate(
        expression, world, await_promise,
        base::BindOnce(&EvalJob::OnOutcome, base::Unretained(this)));
  }

 private:
  // content::WebContentsObserver:
  void PrimaryPageChanged(content::Page& page) override {
    Fail("Frame navigated");
  }

  void WebContentsDestroyed() override { Fail("The page was closed"); }

  void OnOutcome(mojom::ScriptOutcomePtr outcome) {
    base::DictValue out = base::DictValue()
                              .Set("value", std::move(outcome->value))
                              .Set("type", std::move(outcome->type));
    if (outcome->exception) {
      out.Set("exception", std::move(*outcome->exception));
    }
    Finish(std::move(out));
  }

  void Fail(const char* reason) { Finish(ErrorResult(reason)); }

  void Finish(base::DictValue out) {
    auto done = std::move(done_);
    delete this;
    std::move(done).Run(std::move(out));
  }

  mojo::AssociatedRemote<mojom::PageScript> script_;
  base::OneShotTimer deadline_;
  base::OnceCallback<void(base::DictValue)> done_;
};

}  // namespace

void EvaluateInPage(content::WebContents* contents,
                    const std::string& expression,
                    bool isolated_world,
                    bool await_promise,
                    base::TimeDelta timeout,
                    base::OnceCallback<void(base::DictValue)> done) {
  content::RenderFrameHost* frame =
      contents ? contents->GetPrimaryMainFrame() : nullptr;
  if (!frame || !frame->IsRenderFrameLive()) {
    // A frame without a live renderer never answers a script.
    std::move(done).Run(ErrorResult(frame ? "The page has no renderer yet"
                                          : "No active frame"));
    return;
  }
  auto* job = new EvalJob(contents, std::move(done));
  job->Start(*frame, expression,
             isolated_world ? mojom::ScriptWorld::kIsolated
                            : mojom::ScriptWorld::kMain,
             await_promise, timeout);
}

}  // namespace luzarix::control
