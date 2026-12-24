// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/tracer_watch.h"

#include <algorithm>
#include <memory>
#include <utility>

#include "base/functional/bind.h"
#include "base/numerics/safe_conversions.h"
#include "base/strings/string_number_conversions.h"
#include "base/values.h"
#include "content/public/browser/navigation_handle.h"
#include "content/public/browser/page.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "luzarix/browser/control/context_registry.h"
#include "mojo/public/cpp/bindings/associated_remote.h"
#include "mojo/public/cpp/bindings/pending_remote.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_provider.h"

namespace luzarix::control {

namespace {

constexpr int kDefaultIntervalMs = 250;
constexpr int kShortestIntervalMs = 50;

void Tell(ContextRegistry* registry,
          OpenContext* ctx,
          const std::string& page_id,
          const std::string& watch) {
  const uint64_t revision = ++ctx->tracer_revisions[page_id];
  registry->emitter().Run(
      "tracer.changed",
      base::DictValue()
          .Set("profile", ctx->profile_id)
          .Set("page", page_id)
          .Set("watch", watch)
          .Set("revision", base::saturated_cast<int>(revision)));
}

}  // namespace

TracerWatch::TracerWatch(content::WebContents* page,
                         base::TimeDelta interval,
                         base::RepeatingClosure changed)
    : content::WebContentsObserver(page),
      interval_(interval),
      changed_(std::move(changed)) {
  page->GetPrimaryMainFrame()->ForEachRenderFrameHost(
      [this](content::RenderFrameHost* frame) { Follow(frame); });
}

TracerWatch::~TracerWatch() = default;

void TracerWatch::Follow(content::RenderFrameHost* frame) {
  if (!frame->IsRenderFrameLive() || frames_.contains(frame->GetGlobalId())) {
    return;
  }
  mojo::PendingRemote<mojom::ChangeListener> listener;
  frames_[frame->GetGlobalId()] =
      listeners_.Add(this, listener.InitWithNewPipeAndPassReceiver());
  mojo::AssociatedRemote<mojom::TracerAgent> agent;
  frame->GetRemoteAssociatedInterfaces()->GetInterface(&agent);
  agent->Watch(static_cast<uint32_t>(interval_.InMilliseconds()),
               std::move(listener));
}

void TracerWatch::DidFinishNavigation(content::NavigationHandle* handle) {
  if (!handle->HasCommitted() ||
      !handle->GetRenderFrameHost()->GetPage().IsPrimary()) {
    return;
  }
  Follow(handle->GetRenderFrameHost());
  OnChanged();
}

void TracerWatch::RenderFrameDeleted(content::RenderFrameHost* frame) {
  const auto found = frames_.find(frame->GetGlobalId());
  if (found != frames_.end()) {
    listeners_.Remove(found->second);
    frames_.erase(found);
    OnChanged();
  }
}

void TracerWatch::OnChanged() {
  if (!waiting_.IsRunning()) {
    const base::TimeDelta left = reported_ + interval_ - base::TimeTicks::Now();
    waiting_.Start(FROM_HERE, std::max(left, base::TimeDelta()), this,
                   &TracerWatch::Report);
  }
}

void TracerWatch::Report() {
  reported_ = base::TimeTicks::Now();
  changed_.Run();
}

std::string OpenWatch(ContextRegistry& registry,
                      OpenContext& ctx,
                      content::WebContents* page,
                      const std::string& page_id,
                      std::optional<int> interval_ms) {
  const std::string id = "w" + base::NumberToString(ctx.next_watch_seq++);
  const int interval =
      std::max(interval_ms.value_or(kDefaultIntervalMs), kShortestIntervalMs);
  // The registry owns the context, the context its watches.
  ctx.watches[page_id][id] = std::make_unique<TracerWatch>(
      page, base::Milliseconds(interval),
      base::BindRepeating(&Tell, base::Unretained(&registry),
                          base::Unretained(&ctx), page_id, id));
  return id;
}

bool CloseWatch(OpenContext& ctx, const std::string& id) {
  for (auto& [page_id, watches] : ctx.watches) {
    if (watches.erase(id) > 0) {
      return true;
    }
  }
  return false;
}

}  // namespace luzarix::control
