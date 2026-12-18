// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/isolated_eval.h"

#include <atomic>
#include <cstdint>
#include <memory>
#include <utility>

#include "base/json/string_escape.h"
#include "base/memory/weak_ptr.h"
#include "base/strings/stringprintf.h"
#include "base/strings/utf_string_conversions.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/weak_document_ptr.h"
#include "content/public/browser/web_contents.h"
#include "content/public/common/isolated_world_ids.h"

namespace luzarix::control {

namespace {

constexpr int32_t kControlIsolatedWorld =
    content::ISOLATED_WORLD_ID_CONTENT_END + 1;

uint64_t NextSlotId() {
  static std::atomic<uint64_t> counter{1};
  return counter.fetch_add(1, std::memory_order_relaxed);
}

void RunFrameScript(content::RenderFrameHost* frame,
                    const std::u16string& script,
                    bool isolated_world,
                    content::RenderFrameHost::JavaScriptResultCallback cb) {
  if (isolated_world) {
    frame->ExecuteJavaScriptInIsolatedWorld(script, std::move(cb),
                                            kControlIsolatedWorld);
  } else {
    frame->ExecuteJavaScriptForTests(script, std::move(cb),
                                     content::ISOLATED_WORLD_ID_GLOBAL);
  }
}

class EvalJob {
 public:
  EvalJob(content::WeakDocumentPtr document,
          uint64_t slot,
          bool isolated,
          base::TimeDelta timeout,
          base::OnceCallback<void(base::DictValue)> done)
      : document_(document),
        slot_(slot),
        isolated_(isolated),
        deadline_(base::TimeTicks::Now() + timeout),
        done_(std::move(done)) {}

  void Start(const std::u16string& bootstrap) {
    content::RenderFrameHost* frame = document_.AsRenderFrameHostIfValid();
    if (!frame || !frame->IsRenderFrameLive()) {
      // A frame without a live renderer never answers a script.
      Finish(ErrorResult(frame ? "The page has no renderer yet"
                               : "Page closed before evaluation"));
      return;
    }
    // The deadline holds even when a script never answers.
    deadline_timer_.Start(FROM_HERE, deadline_ - base::TimeTicks::Now(),
                          base::BindOnce(&EvalJob::Finish,
                                         weak_factory_.GetWeakPtr(),
                                         ErrorResult("Evaluation timed out")));
    RunFrameScript(frame, bootstrap, isolated_,
                   base::BindOnce(&EvalJob::OnBootstrap,
                                  weak_factory_.GetWeakPtr()));
  }

 private:
  static base::DictValue ErrorResult(std::string message) {
    return base::DictValue()
        .Set("value", base::Value())
        .Set("type", "undefined")
        .Set("exception", std::move(message));
  }

  void OnBootstrap(base::Value result) {
    if (const base::DictValue* dict = result.GetIfDict()) {
      if (dict->FindBool("done").value_or(false)) {
        Finish(ExtractPayload(*dict));
        return;
      }
    }
    poll_timer_.Start(
        FROM_HERE, base::Milliseconds(15),
        base::BindRepeating(&EvalJob::Poll, weak_factory_.GetWeakPtr()));
  }

  void Poll() {
    if (in_flight_) {
      return;
    }
    content::RenderFrameHost* frame = document_.AsRenderFrameHostIfValid();
    if (!frame || base::TimeTicks::Now() >= deadline_) {
      Finish(ErrorResult(frame ? "Evaluation timed out" : "Frame navigated"));
      return;
    }
    in_flight_ = true;
    const std::u16string check = base::UTF8ToUTF16(base::StringPrintf(
        "(() => { const s = globalThis.__lzx_eval && "
        "globalThis.__lzx_eval[%llu]; if (s && s.done) { delete "
        "globalThis.__lzx_eval[%llu]; return s; } return null; })()",
        static_cast<unsigned long long>(slot_),
        static_cast<unsigned long long>(slot_)));
    RunFrameScript(frame, check, isolated_,
                   base::BindOnce(&EvalJob::OnPoll, weak_factory_.GetWeakPtr()));
  }

  void OnPoll(base::Value result) {
    in_flight_ = false;
    if (const base::DictValue* dict = result.GetIfDict()) {
      if (dict->FindBool("done").value_or(false)) {
        Finish(ExtractPayload(*dict));
      }
    }
  }

  static base::DictValue ExtractPayload(const base::DictValue& slot) {
    base::DictValue out;
    const base::Value* val = slot.Find("value");
    out.Set("value", val ? val->Clone() : base::Value());
    const std::string* kind = slot.FindString("type");
    out.Set("type", kind ? *kind : "undefined");
    if (const std::string* err = slot.FindString("exception")) {
      out.Set("exception", *err);
    }
    return out;
  }

  void Finish(base::DictValue out) {
    poll_timer_.Stop();
    deadline_timer_.Stop();
    auto cb = std::move(done_);
    delete this;
    std::move(cb).Run(std::move(out));
  }

  content::WeakDocumentPtr document_;
  uint64_t slot_;
  bool isolated_;
  bool in_flight_ = false;
  base::TimeTicks deadline_;
  base::RepeatingTimer poll_timer_;
  base::OneShotTimer deadline_timer_;
  base::OnceCallback<void(base::DictValue)> done_;
  // Answers of scripts that come after Finish() find no job.
  base::WeakPtrFactory<EvalJob> weak_factory_{this};
};

std::u16string BuildBootstrapScript(uint64_t slot,
                                    const std::string& expression,
                                    bool await_promise) {
  const char* maybe_await = await_promise ? "await " : "";
  return base::UTF8ToUTF16(base::StringPrintf(
      "(() => {"
      " const pack = (v) => ({ done: true, type: typeof v,"
      "   value: v === undefined || typeof v === 'function' ||"
      "          typeof v === 'symbol' ? null : v });"
      " const fail = (e) => ({ done: true, type: 'undefined', value: null,"
      "   exception: String(e && (e.stack || e.message || e)) });"
      " if (!%s) {"
      "   try { return pack((0, eval)(%s)); } catch (e) { return fail(e); }"
      " }"
      " const table = (globalThis.__lzx_eval ||= Object.create(null));"
      " table[%llu] = { done: false };"
      " (async () => {"
      "   try { table[%llu] = pack(%s(0, eval)(%s)); }"
      "   catch (e) { table[%llu] = fail(e); }"
      " })();"
      " return { done: false };"
      "})()",
      await_promise ? "true" : "false",
      base::GetQuotedJSONString(expression).c_str(),
      static_cast<unsigned long long>(slot),
      static_cast<unsigned long long>(slot), maybe_await,
      base::GetQuotedJSONString(expression).c_str(),
      static_cast<unsigned long long>(slot)));
}

}  // namespace

void EvaluateInPage(content::WebContents* contents,
                    const std::string& expression,
                    bool isolated_world,
                    bool await_promise,
                    base::TimeDelta timeout,
                    base::OnceCallback<void(base::DictValue)> done) {
  content::RenderFrameHost* frame =
      contents ? contents->GetPrimaryMainFrame() : nullptr;
  if (!frame) {
    std::move(done).Run(base::DictValue()
                            .Set("value", base::Value())
                            .Set("type", "undefined")
                            .Set("exception", "No active frame"));
    return;
  }
  const uint64_t slot = NextSlotId();
  auto* job = new EvalJob(frame->GetWeakDocumentPtr(), slot, isolated_world,
                          timeout, std::move(done));
  job->Start(BuildBootstrapScript(slot, expression, await_promise));
}

}  // namespace luzarix::control
