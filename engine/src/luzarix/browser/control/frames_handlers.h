// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_FRAMES_HANDLERS_H_
#define LUZARIX_BROWSER_CONTROL_FRAMES_HANDLERS_H_

#include <cstdint>
#include <memory>
#include <string>
#include <string_view>

#include "base/memory/raw_ptr.h"
#include "base/process/kill.h"
#include "base/timer/timer.h"
#include "base/values.h"
#include "content/public/browser/web_contents_observer.h"
#include "luzarix/browser/control/context_registry.h"
#include "ui/gfx/geometry/size.h"

namespace content {
class RenderWidgetHostView;
}

namespace luzarix::capture {
class PageCapture;
}

namespace luzarix::control {

// One `frames.open` delivery (docs/reference/frames.md): the pictures of one
// page of a context in a named frame ring, and in its GPU textures for
// `texture`. The capture follows the page to a new view after a cross-process
// navigation and stops when the page or its renderer is gone; the ring stays
// named the same.
class FramesDelivery : public content::WebContentsObserver {
 public:
  // |emit| sends `frames.stats` {profile, frames: |id|, fps, dropped,
  // latency_ms} once a second while frames are captured.
  FramesDelivery(content::WebContents* page,
                 std::wstring ring_name,
                 int max_fps,
                 bool textures,
                 gfx::Size max_size,
                 std::string profile,
                 std::string id,
                 RpcEventCallback emit);
  FramesDelivery(const FramesDelivery&) = delete;
  FramesDelivery& operator=(const FramesDelivery&) = delete;
  ~FramesDelivery() override;

  // Whether frames are being captured (the page has a view).
  bool capturing() const { return capture_ != nullptr; }
  // The ring's frame size in pixels (empty while the page has no size).
  gfx::Size size() const;

 private:
  // Captures the page's current view, replacing an earlier capture.
  void Restart();
  void SendStats();

  // content::WebContentsObserver:
  void RenderFrameHostChanged(content::RenderFrameHost* old_host,
                              content::RenderFrameHost* new_host) override;
  void PrimaryPageChanged(content::Page& page) override;
  void PrimaryMainFrameRenderProcessGone(
      base::TerminationStatus status) override;
  void WebContentsDestroyed() override;

  const std::wstring ring_name_;
  const int max_fps_;
  const bool textures_;
  const gfx::Size max_size_;
  const std::string profile_;
  const std::string id_;
  const RpcEventCallback emit_;
  raw_ptr<content::RenderWidgetHostView> view_ = nullptr;
  std::unique_ptr<capture::PageCapture> capture_;
  // Frames of the captures replaced so far, and the total at the last stats.
  uint64_t earlier_frames_ = 0;
  uint64_t reported_frames_ = 0;
  base::RepeatingTimer stats_timer_;
};

// Whether |method| is `frames.open` or `frames.close`.
bool IsFramesMethod(std::string_view method);

// Serves those methods on an open profile context.
void DispatchFramesMethod(ContextRegistry& registry,
                          std::string_view method,
                          const base::DictValue& params,
                          RpcReplyCallback reply,
                          RpcErrorCallback fail);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_FRAMES_HANDLERS_H_
