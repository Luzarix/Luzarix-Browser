// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/tracer/frame_answers.h"

#include <utility>

#include "base/functional/bind.h"
#include "base/location.h"
#include "base/task/sequenced_task_runner.h"
#include "base/time/time.h"
#include "content/public/browser/render_frame_host.h"

namespace luzarix::tracer {

namespace {

constexpr base::TimeDelta kLongestAnswer = base::Seconds(5);

}  // namespace

FrameAnswers::FrameAnswers(content::WebContents* page, base::OnceClosure done)
    : content::WebContentsObserver(page), done_(std::move(done)) {}

FrameAnswers::~FrameAnswers() = default;

base::OnceClosure FrameAnswers::Expect(content::RenderFrameHost& frame) {
  const content::GlobalRenderFrameHostId id = frame.GetGlobalId();
  owing_.insert(id);
  return base::BindOnce(&FrameAnswers::OnAnswer, weak_factory_.GetWeakPtr(),
                        id);
}

void FrameAnswers::AllAsked() {
  all_asked_ = true;
  if (owing_.empty()) {
    Finish();
    return;
  }
  deadline_.Start(FROM_HERE, kLongestAnswer, this, &FrameAnswers::Finish);
}

void FrameAnswers::RenderFrameDeleted(content::RenderFrameHost* frame) {
  OnAnswer(frame->GetGlobalId());
}

void FrameAnswers::WebContentsDestroyed() {
  if (all_asked_) {
    Finish();
  }
}

void FrameAnswers::OnAnswer(content::GlobalRenderFrameHostId frame) {
  if (owing_.erase(frame) && owing_.empty() && all_asked_) {
    Finish();
  }
}

void FrameAnswers::Finish() {
  // Not from inside an answer or the observer's call: what follows may close
  // the page and drops the pipes the answers came through.
  base::SequencedTaskRunner::GetCurrentDefault()->PostTask(FROM_HERE,
                                                           std::move(done_));
  delete this;
}

}  // namespace luzarix::tracer
