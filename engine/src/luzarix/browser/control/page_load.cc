// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/page_load.h"

#include <utility>

#include "base/functional/bind.h"
#include "base/task/sequenced_task_runner.h"
#include "content/public/browser/navigation_controller.h"
#include "content/public/browser/navigation_handle.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/visibility.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/drawn_document.h"
#include "net/http/http_response_headers.h"

namespace luzarix::control {

namespace {

constexpr base::TimeDelta kQuiet = base::Milliseconds(500);
// Chrome itself draws after half a second without a first paint; input waits
// for that by itself (PageInput).
constexpr base::TimeDelta kLongestDrawing = base::Milliseconds(700);
constexpr int kDefaultTimeoutMs = 30000;

}  // namespace

// static
void PageLoad::Watch(content::WebContents* page,
                     Until until,
                     base::TimeDelta timeout,
                     bool already_started,
                     Done done) {
  auto* load = new PageLoad(page, until, already_started, std::move(done));
  load->committed_ =
      already_started && !page->GetController().GetPendingEntry();
  if (already_started && !page->IsLoading()) {
    load->timeout_.Start(
        FROM_HERE, base::TimeDelta(),
        base::BindOnce(&PageLoad::Finish, base::Unretained(load)));
    return;
  }
  load->timeout_.Start(
      FROM_HERE, timeout,
      base::BindOnce(&PageLoad::OnTimeout, base::Unretained(load)));
}

PageLoad::PageLoad(content::WebContents* page,
                   Until until,
                   bool already_started,
                   Done done)
    : content::WebContentsObserver(page),
      until_(until),
      done_(std::move(done)),
      first_(already_started ? std::make_optional<int64_t>(0) : std::nullopt) {}

PageLoad::~PageLoad() = default;

void PageLoad::DidStartNavigation(content::NavigationHandle* handle) {
  if (!first_ && handle->IsInPrimaryMainFrame()) {
    first_ = handle->GetNavigationId();
  }
}

void PageLoad::DidFinishNavigation(content::NavigationHandle* handle) {
  if (!handle->IsInPrimaryMainFrame() || committed_ || !first_ ||
      handle->GetNavigationId() < *first_) {
    return;
  }
  if (handle->IsDownload()) {
    outcome_.download = true;
    Finish();
    return;
  }
  if (!handle->HasCommitted()) {
    // A newer navigation took over: that one is waited for.
    if (web_contents()->GetController().GetPendingEntry() &&
        handle->GetNetErrorCode() == net::ERR_ABORTED) {
      return;
    }
    outcome_.error = handle->GetNetErrorCode() == net::OK
                         ? net::ERR_ABORTED
                         : handle->GetNetErrorCode();
    Finish();
    return;
  }
  if (const net::HttpResponseHeaders* headers = handle->GetResponseHeaders()) {
    outcome_.status = headers->response_code();
  }
  // A server's own error page (404) is a page; Chrome's stands for a failure.
  if (handle->IsErrorPage() && handle->GetNetErrorCode() != net::OK) {
    outcome_.error = handle->GetNetErrorCode();
    Finish();
    return;
  }
  committed_ = true;
  // A document that is already there (a fragment, a page taken back from the
  // back/forward cache) fires no load events again.
  if (until_ == Until::kCommit || handle->IsSameDocument() ||
      handle->IsServedFromBackForwardCache()) {
    Finish();
  }
}

void PageLoad::DOMContentLoaded(content::RenderFrameHost* frame) {
  if (!committed_ || !frame->IsInPrimaryMainFrame()) {
    return;
  }
  if (until_ == Until::kDomContentLoaded) {
    Reached();
  } else if (!loaded_) {
    still_loading_.Start(FROM_HERE, kQuiet, this, &PageLoad::OnStillLoading);
  }
}

void PageLoad::DocumentOnLoadCompletedInPrimaryMainFrame() {
  if (committed_) {
    Loaded();
  }
}

void PageLoad::DidStopLoading() {
  // A load that was stopped fires no `load` event.
  if (committed_ && !loaded_) {
    Loaded();
  }
}

void PageLoad::ResourceLoadComplete(
    content::RenderFrameHost* frame,
    const content::GlobalRequestID& request_id,
    const GURL& original_url,
    const blink::mojom::ResourceLoadInfo& info) {
  if (quiet_.IsRunning()) {
    quiet_.Reset();
  }
  if (still_loading_.IsRunning()) {
    still_loading_.Reset();
  }
}

void PageLoad::PrimaryMainFrameRenderProcessGone(
    base::TerminationStatus status) {
  // The document that was loading went with it, or the address itself ends the
  // process (chrome://crash). A navigation still under way gets another one.
  if (committed_ || !first_) {
    outcome_.crashed = true;
    Finish();
  }
}

void PageLoad::WebContentsDestroyed() {
  Finish();
}

void PageLoad::OnStillLoading() {
  if (web_contents()->GetVisibility() != content::Visibility::VISIBLE) {
    hidden_styles_.Update(*web_contents());
  }
}

void PageLoad::Loaded() {
  loaded_ = true;
  still_loading_.Stop();
  if (until_ != Until::kNetworkIdle) {
    Reached();
  } else if (!quiet_.IsRunning()) {
    quiet_.Start(FROM_HERE, kQuiet,
                 base::BindOnce(&PageLoad::Reached, base::Unretained(this)));
  }
}

void PageLoad::Reached() {
  if (reached_) {
    return;
  }
  reached_ = true;
  timeout_.Stop();
  if (web_contents()->GetVisibility() != content::Visibility::VISIBLE) {
    Finish();
    return;
  }
  drawing_.Start(FROM_HERE, kLongestDrawing,
                 base::BindOnce(&PageLoad::Finish, base::Unretained(this)));
  WhenDrawn(*web_contents()->GetPrimaryMainFrame(),
            base::BindOnce(
                [](base::WeakPtr<PageLoad> load, bool drawn) {
                  if (load) {
                    load->Finish();
                  }
                },
                weak_factory_.GetWeakPtr()));
}

void PageLoad::OnTimeout() {
  outcome_.timed_out = true;
  Finish();
}

void PageLoad::Finish() {
  base::WeakPtr<content::WebContents> page;
  if (web_contents() && !web_contents()->IsBeingDestroyed()) {
    page = web_contents()->GetWeakPtr();
  }
  Observe(nullptr);
  timeout_.Stop();
  quiet_.Stop();
  drawing_.Stop();
  still_loading_.Stop();
  // Not from inside the observer's call: the answer may close the page.
  base::SequencedTaskRunner::GetCurrentDefault()->PostTask(
      FROM_HERE, base::BindOnce(
                     [](base::WeakPtr<content::WebContents> page, Done done,
                        Outcome outcome) {
                       outcome.page = page.get();
                       std::move(done).Run(outcome);
                     },
                     std::move(page), std::move(done_), outcome_));
  delete this;
}

PageLoad::Until UntilOf(const base::DictValue& params) {
  const std::string* wait = params.FindString("wait");
  if (!wait || *wait == "load") {
    return PageLoad::Until::kLoad;
  }
  if (*wait == "commit") {
    return PageLoad::Until::kCommit;
  }
  return *wait == "network_idle" ? PageLoad::Until::kNetworkIdle
                                 : PageLoad::Until::kDomContentLoaded;
}

base::TimeDelta TimeoutOf(const base::DictValue& params) {
  return base::Milliseconds(
      params.FindInt("timeout_ms").value_or(kDefaultTimeoutMs));
}

}  // namespace luzarix::control
