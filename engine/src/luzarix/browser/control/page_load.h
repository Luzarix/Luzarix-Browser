// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_LOAD_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_LOAD_H_

#include <cstdint>
#include <optional>
#include <string>

#include "base/functional/callback.h"
#include "base/memory/raw_ptr.h"
#include "base/memory/weak_ptr.h"
#include "base/process/kill.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "base/values.h"
#include "content/public/browser/web_contents_observer.h"
#include "luzarix/browser/control/hidden_styles.h"
#include "net/base/net_errors.h"

namespace luzarix::control {

// Waits until a page's next navigation counts as done (lba/1 `WaitUntil`).
// Deletes itself after |done|.
class PageLoad : public content::WebContentsObserver {
 public:
  enum class Until { kCommit, kDomContentLoaded, kLoad, kNetworkIdle };

  struct Outcome {
    // The page, null when it was closed meanwhile.
    raw_ptr<content::WebContents> page = nullptr;
    // HTTP status of the main document, 0 without a response.
    int status = 0;
    // Why the navigation failed.
    net::Error error = net::OK;
    bool timed_out = false;
    // The page's process ended before it was done.
    bool crashed = false;
    // The address was a file: it is downloaded, the page stays what it was.
    bool download = false;
  };
  using Done = base::OnceCallback<void(Outcome)>;

  // Call right before the navigation starts; with |already_started| right
  // after it (a new tab), a page that is not loading then is done.
  static void Watch(content::WebContents* page,
                    Until until,
                    base::TimeDelta timeout,
                    bool already_started,
                    Done done);

  PageLoad(const PageLoad&) = delete;
  PageLoad& operator=(const PageLoad&) = delete;

 private:
  PageLoad(content::WebContents* page,
           Until until,
           bool already_started,
           Done done);
  ~PageLoad() override;

  // content::WebContentsObserver:
  void DidStartNavigation(content::NavigationHandle* handle) override;
  void DidFinishNavigation(content::NavigationHandle* handle) override;
  void DOMContentLoaded(content::RenderFrameHost* frame) override;
  void DocumentOnLoadCompletedInPrimaryMainFrame() override;
  void DidStopLoading() override;
  void ResourceLoadComplete(
      content::RenderFrameHost* frame,
      const content::GlobalRequestID& request_id,
      const GURL& original_url,
      const blink::mojom::ResourceLoadInfo& info) override;
  void PrimaryMainFrameRenderProcessGone(
      base::TerminationStatus status) override;
  void WebContentsDestroyed() override;

  // The document is there and its files have stopped coming, but not its
  // `load`: a hidden page may wait for its styles.
  void OnStillLoading();
  void Loaded();
  // The page got where the caller wanted it. A shown page then draws once:
  // until it has, Chrome drops the clicks and keys sent to it.
  void Reached();
  void OnTimeout();
  void Finish();

  const Until until_;
  Done done_;
  Outcome outcome_;
  // The first navigation that is waited for: one under way before (a new tab's
  // own page) is not. Ids grow with every navigation.
  std::optional<int64_t> first_;
  bool committed_ = false;
  bool loaded_ = false;
  bool reached_ = false;
  base::OneShotTimer timeout_;
  // Restarted by every finished request once the page has loaded.
  base::OneShotTimer quiet_;
  base::OneShotTimer drawing_;
  // Between the document and its `load`, restarted by every finished request.
  base::RepeatingTimer still_loading_;
  HiddenStyles hidden_styles_;
  base::WeakPtrFactory<PageLoad> weak_factory_{this};
};

// `wait` and `timeout_ms` of a call.
PageLoad::Until UntilOf(const base::DictValue& params);
base::TimeDelta TimeoutOf(const base::DictValue& params);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_LOAD_H_
