// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_FRAME_ANSWERS_H_
#define LUZARIX_BROWSER_TRACER_FRAME_ANSWERS_H_

#include <set>

#include "base/functional/callback.h"
#include "base/memory/weak_ptr.h"
#include "base/timer/timer.h"
#include "content/public/browser/global_routing_id.h"
#include "content/public/browser/web_contents_observer.h"

namespace luzarix::tracer {

// Waits for the answers of a page's frames to one question. Two kinds of
// frames never answer and are not waited for: one that is replaced meanwhile
// (a frame of another site gets a process of its own) loses the question
// without a sign of it, and one whose scripts never pause. Deletes itself once
// it is done.
class FrameAnswers : public content::WebContentsObserver {
 public:
  // |done| runs once, from a task of its own.
  FrameAnswers(content::WebContents* page, base::OnceClosure done);
  FrameAnswers(const FrameAnswers&) = delete;
  FrameAnswers& operator=(const FrameAnswers&) = delete;

  // |frame| is asked: the closure is run with its answer.
  base::OnceClosure Expect(content::RenderFrameHost& frame);

  // Every frame is asked. Nothing may use this object afterwards.
  void AllAsked();

 private:
  ~FrameAnswers() override;

  // content::WebContentsObserver:
  void RenderFrameDeleted(content::RenderFrameHost* frame) override;
  void WebContentsDestroyed() override;

  void OnAnswer(content::GlobalRenderFrameHostId frame);
  void Finish();

  std::set<content::GlobalRenderFrameHostId> owing_;
  bool all_asked_ = false;
  base::OnceClosure done_;
  base::OneShotTimer deadline_;
  base::WeakPtrFactory<FrameAnswers> weak_factory_{this};
};

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_FRAME_ANSWERS_H_
