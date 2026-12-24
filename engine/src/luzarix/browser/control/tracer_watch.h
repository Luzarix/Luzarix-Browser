// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_TRACER_WATCH_H_
#define LUZARIX_BROWSER_CONTROL_TRACER_WATCH_H_

#include <map>
#include <optional>
#include <string>

#include "base/functional/callback.h"
#include "base/time/time.h"
#include "base/timer/timer.h"
#include "content/public/browser/global_routing_id.h"
#include "content/public/browser/web_contents_observer.h"
#include "luzarix/common/mojom/tracer.mojom.h"
#include "mojo/public/cpp/bindings/receiver_set.h"

namespace luzarix::control {

class ContextRegistry;
struct OpenContext;

// One `tracer.watch`: follows every frame of a page and reports, at most once
// per interval, that what a snapshot shows may have changed.
class TracerWatch : public content::WebContentsObserver,
                    public mojom::ChangeListener {
 public:
  TracerWatch(content::WebContents* page,
              base::TimeDelta interval,
              base::RepeatingClosure changed);
  TracerWatch(const TracerWatch&) = delete;
  TracerWatch& operator=(const TracerWatch&) = delete;
  ~TracerWatch() override;

 private:
  // mojom::ChangeListener:
  void OnChanged() override;

  // content::WebContentsObserver:
  void DidFinishNavigation(content::NavigationHandle* handle) override;
  void RenderFrameDeleted(content::RenderFrameHost* frame) override;

  void Follow(content::RenderFrameHost* frame);
  void Report();

  const base::TimeDelta interval_;
  const base::RepeatingClosure changed_;
  base::TimeTicks reported_;
  // Runs while a change waits for the interval to pass.
  base::OneShotTimer waiting_;
  mojo::ReceiverSet<mojom::ChangeListener> listeners_;
  std::map<content::GlobalRenderFrameHostId, mojo::ReceiverId> frames_;
};

// Opens a watch of |page| (|page_id|) that sends `tracer.changed` with the next
// revision; returns its id. It closes with the page or its context.
std::string OpenWatch(ContextRegistry& registry,
                      OpenContext& ctx,
                      content::WebContents* page,
                      const std::string& page_id,
                      std::optional<int> interval_ms);

// False when |ctx| has no watch |id|.
bool CloseWatch(OpenContext& ctx, const std::string& id);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_TRACER_WATCH_H_
